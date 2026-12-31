package uk.co.tinpot.foolscap

import android.app.PendingIntent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import androidx.annotation.OptIn
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.ForwardingPlayer
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackParameters
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.DefaultHttpDataSource
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import androidx.media3.session.CommandButton
import androidx.media3.session.LibraryResult
import androidx.media3.session.MediaLibraryService
import androidx.media3.session.MediaSession
import com.google.common.collect.ImmutableList
import androidx.media3.session.MediaLibraryService.LibraryParams
import androidx.media3.session.MediaLibraryService.MediaLibrarySession
import androidx.media3.session.SessionCommand
import androidx.media3.session.SessionError
import androidx.media3.session.SessionResult
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture
import android.net.Uri
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

// The player proper (SPEC.md §9.1). It runs as a media service in a
// process of its own, so it keeps going when the app is off the screen or
// swiped away, owns the lock-screen controls, and answers headphone and
// car buttons. The page never plays anything itself on a phone; it asks
// this service to, through PlayerPlugin. A car asks it too (SPEC.md
// §9.2b): it is a library a car's screen can look through, read from
// what the app last wrote down (car.json), so that it answers whether or
// not the app is open.
@OptIn(UnstableApi::class)
class PlaybackService : MediaLibraryService() {
  companion object {
    const val LOOP = "uk.co.tinpot.foolscap.LOOP"
    const val SKIPS = "uk.co.tinpot.foolscap.SKIPS"
    const val SLEEP = "uk.co.tinpot.foolscap.SLEEP"
    const val AFTER = "uk.co.tinpot.foolscap.AFTER"
    const val FORGET = "uk.co.tinpot.foolscap.FORGET"
    const val LIST = "list"
    const val AGAIN = "again"
    const val A = "a"
    const val B = "b"
    const val LEFT = "playing.json"
    const val CAR = "car.json"
    const val ROOT = "root"
    const val NEXT = "next"
    const val SHELVES = "shelves"
    const val HELD = "held"
    const val FADE = 6000L
  }

  private var session: MediaLibrarySession? = null
  private val handler = Handler(Looper.getMainLooper())

  // Repeat a stretch: when playback reaches b, go back to a. Milliseconds;
  // b < 0 means off.
  private var loopA = 0L
  private var loopB = -1L
  private val loopTick = object : Runnable {
    override fun run() {
      val p = session?.player
      if (p != null && loopB > loopA) {
        if (p.isPlaying && p.currentPosition >= loopB) p.seekTo(loopA)
        handler.postDelayed(this, 40)
      }
    }
  }

  // Stop after a while: the sound fades over the last few seconds, then
  // playing pauses. When, by the clock that runs while the phone sleeps;
  // negative means off.
  private var sleepAt = -1L
  private val sleepTick = object : Runnable {
    override fun run() {
      val p = session?.player ?: return
      if (sleepAt < 0) return
      val left = sleepAt - SystemClock.elapsedRealtime()
      if (left <= 0) {
        sleepAt = -1
        p.pause()
        p.volume = 1f
        return
      }
      if (left < FADE) p.volume = maxOf(0.05f, left.toFloat() / FADE)
      handler.postDelayed(this, 250)
    }
  }

  // Where playing has got to is written down as it goes, so that the app
  // can record it when it is next open, however long it was gone.
  private val leftTick = object : Runnable {
    override fun run() {
      val p = session?.player ?: return
      if (p.isPlaying) noteLeft()
      handler.postDelayed(this, 5000)
    }
  }

  // What to go on to when this one ends, as the page said ahead of time
  // (SPEC.md §4.1): these in order, each as PlayerPlugin's `load` takes
  // it. And those finished since the page last recorded anything.
  private val after = ArrayDeque<JSONObject>()
  private val done = ArrayList<String>()
  // Those left part way because something else was chosen from a car,
  // with where each had got to: the page was not there to record it.
  private val parted = ArrayList<JSONObject>()

  private fun goOn(): Boolean {
    val p = session?.player ?: return false
    val next = after.removeFirstOrNull() ?: return false
    p.currentMediaItem?.mediaId?.takeIf { it.isNotBlank() }?.let { done.add(it) }
    val url = next.optString("url")
    skipping.back = next.optLong("a", 10_000)
    skipping.forward = next.optLong("b", 30_000)
    val item = MediaItem.Builder()
      .setMediaId(next.optString("key"))
      .setUri(if (url.startsWith("/")) Uri.fromFile(File(url)) else Uri.parse(url))
      .setMediaMetadata(
        MediaMetadata.Builder().setTitle(next.optString("title")).setArtist(next.optString("artist")).build()
      )
      .build()
    p.playbackParameters = PlaybackParameters(next.optDouble("speed", 1.0).toFloat(), 1f)
    p.setMediaItem(item, next.optLong("position", 0))
    p.prepare()
    p.play()
    noteLeft()
    return true
  }

  private fun noteLeft() {
    val p = session?.player ?: return
    val key = p.currentMediaItem?.mediaId ?: return
    if (key.isBlank()) return
    try {
      val words = JSONObject()
        .put("key", key)
        .put("position", p.currentPosition)
        .put("ended", p.playbackState == Player.STATE_ENDED)
        .put("done", JSONArray(done))
        .put("parted", JSONArray(parted))
        .toString()
      val draft = File(filesDir, "$LEFT.part")
      draft.writeText(words)
      draft.renameTo(File(filesDir, LEFT))
    } catch (e: Exception) {
      // Nothing to be done; the page records it too while it is open.
    }
  }

  // "Next" and "previous" from headphones, a car or a watch mean skip
  // forward and skip back in a podcast player, not another episode. How
  // far is the shelf's to say.
  private inner class SkippingPlayer(player: Player) : ForwardingPlayer(player) {
    var back = 10_000L
    var forward = 30_000L
    private val extra = Player.Commands.Builder()
      .addAll(Player.COMMAND_SEEK_TO_NEXT, Player.COMMAND_SEEK_TO_PREVIOUS)
      .build()

    override fun getAvailableCommands(): Player.Commands =
      super.getAvailableCommands().buildUpon().addAll(extra).build()

    override fun isCommandAvailable(command: Int): Boolean =
      extra.contains(command) || super.isCommandAvailable(command)

    override fun getSeekBackIncrement(): Long = back
    override fun getSeekForwardIncrement(): Long = forward
    override fun seekBack() = seekTo(maxOf(0, currentPosition - back))
    override fun seekForward() {
      val end = duration
      val to = currentPosition + forward
      seekTo(if (end > 0) minOf(to, end) else to)
    }
    override fun seekToNext() = seekForward()
    override fun seekToPrevious() = seekBack()
  }

  private lateinit var skipping: SkippingPlayer

  override fun onCreate() {
    super.onCreate()
    // Feeds often give an http address that redirects to https.
    val http = DefaultHttpDataSource.Factory()
      .setAllowCrossProtocolRedirects(true)
      .setUserAgent("Foolscap")
    val player = ExoPlayer.Builder(this)
      .setMediaSourceFactory(
        DefaultMediaSourceFactory(this).setDataSourceFactory(DefaultDataSource.Factory(this, http))
      )
      // true: take audio focus, so a phone call or another player pauses us
      // and we resume after a call.
      .setAudioAttributes(
        AudioAttributes.Builder()
          .setUsage(C.USAGE_MEDIA)
          .setContentType(C.AUDIO_CONTENT_TYPE_SPEECH)
          .build(),
        true
      )
      .setHandleAudioBecomingNoisy(true) // headphones pulled out: pause
      .setWakeMode(C.WAKE_MODE_NETWORK)  // keep the processor and wifi awake while playing
      .build()
    player.addListener(object : Player.Listener {
      override fun onIsPlayingChanged(isPlaying: Boolean) = noteLeft()
      override fun onPlaybackStateChanged(playbackState: Int) {
        if (playbackState == Player.STATE_ENDED && !goOn()) noteLeft()
      }
      // Played through and begun again, where that was asked for: heard once more.
      override fun onPositionDiscontinuity(old: Player.PositionInfo, new: Player.PositionInfo, reason: Int) {
        if (reason == Player.DISCONTINUITY_REASON_AUTO_TRANSITION) {
          old.mediaItem?.mediaId?.takeIf { it.isNotBlank() }?.let { done.add(it) }
          noteLeft()
        }
      }
    })

    val open = packageManager.getLaunchIntentForPackage(packageName)
    val buttons = listOf(
      CommandButton.Builder(CommandButton.ICON_SKIP_BACK)
        .setPlayerCommand(Player.COMMAND_SEEK_BACK)
        .setDisplayName("Skip back")
        .build(),
      CommandButton.Builder(CommandButton.ICON_SKIP_FORWARD)
        .setPlayerCommand(Player.COMMAND_SEEK_FORWARD)
        .setDisplayName("Skip forward")
        .build()
    )
    skipping = SkippingPlayer(player)
    val builder = MediaLibrarySession.Builder(this, skipping, Callback())
      .setMediaButtonPreferences(buttons)
    if (open != null) {
      builder.setSessionActivity(
        PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE)
      )
    }
    session = builder.build()
    handler.postDelayed(leftTick, 5000)
  }

  private inner class Callback : MediaLibrarySession.Callback {
    override fun onConnect(
      session: MediaSession,
      controller: MediaSession.ControllerInfo
    ): MediaSession.ConnectionResult =
      MediaSession.ConnectionResult.AcceptedResultBuilder(session)
        .setAvailableSessionCommands(
          // The library's commands too: without them nothing may look
          // through the lists, and a car is refused outright. Found in
          // use, in a car: it showed the app and played, and its screen
          // hung until it gave up.
          MediaSession.ConnectionResult.DEFAULT_SESSION_AND_LIBRARY_COMMANDS.buildUpon()
            .add(SessionCommand(LOOP, Bundle.EMPTY))
            .add(SessionCommand(SKIPS, Bundle.EMPTY))
            .add(SessionCommand(SLEEP, Bundle.EMPTY))
            .add(SessionCommand(AFTER, Bundle.EMPTY))
            .add(SessionCommand(FORGET, Bundle.EMPTY))
            .build()
        )
        .build()

    override fun onCustomCommand(
      session: MediaSession,
      controller: MediaSession.ControllerInfo,
      customCommand: SessionCommand,
      args: Bundle
    ): ListenableFuture<SessionResult> {
      when (customCommand.customAction) {
        LOOP -> {
          loopA = args.getLong(A, 0)
          loopB = args.getLong(B, -1)
          handler.removeCallbacks(loopTick)
          if (loopB > loopA) handler.post(loopTick)
        }
        SKIPS -> {
          skipping.back = args.getLong(A, 10_000)
          skipping.forward = args.getLong(B, 30_000)
        }
        SLEEP -> {
          // a: how long from now, in milliseconds; negative turns it off.
          val after = args.getLong(A, -1)
          handler.removeCallbacks(sleepTick)
          session.player.volume = 1f
          sleepAt = if (after < 0) -1 else SystemClock.elapsedRealtime() + after
          if (sleepAt >= 0) handler.post(sleepTick)
        }
        AFTER -> {
          after.clear()
          try {
            val list = JSONArray(args.getString(LIST) ?: "[]")
            for (n in 0 until list.length()) after.add(list.getJSONObject(n))
          } catch (e: Exception) {
            // Not to be read: nothing follows.
          }
          session.player.repeatMode =
            if (args.getBoolean(AGAIN, false)) Player.REPEAT_MODE_ONE else Player.REPEAT_MODE_OFF
        }
        FORGET -> { done.clear(); parted.clear() }
        else -> return super.onCustomCommand(session, controller, customCommand, args)
      }
      return Futures.immediateFuture(SessionResult(SessionResult.RESULT_SUCCESS))
    }

    // ---- What a car's screen looks through ------------------------------

    override fun onGetLibraryRoot(
      session: MediaLibrarySession,
      browser: MediaSession.ControllerInfo,
      params: LibraryParams?
    ): ListenableFuture<LibraryResult<MediaItem>> =
      Futures.immediateFuture(LibraryResult.ofItem(folder(ROOT, "Foolscap", null), params))

    override fun onGetChildren(
      session: MediaLibrarySession,
      browser: MediaSession.ControllerInfo,
      parentId: String,
      page: Int,
      pageSize: Int,
      params: LibraryParams?
    ): ListenableFuture<LibraryResult<ImmutableList<MediaItem>>> {
      val all = children(parentId)
      val from = minOf(all.size, maxOf(0, page) * maxOf(1, pageSize))
      val to = minOf(all.size, from + maxOf(1, pageSize))
      return Futures.immediateFuture(LibraryResult.ofItemList(ImmutableList.copyOf(all.subList(from, to)), params))
    }

    override fun onGetItem(
      session: MediaLibrarySession,
      browser: MediaSession.ControllerInfo,
      mediaId: String
    ): ListenableFuture<LibraryResult<MediaItem>> {
      // One of the lists is asked after too, before it is opened.
      if (mediaId == ROOT) return Futures.immediateFuture(LibraryResult.ofItem(folder(ROOT, "Foolscap", null), null))
      (children(ROOT) + children(SHELVES) + shelves().flatMap { children("shelf/" + it.optString("id")) })
        .firstOrNull { it.mediaId == mediaId }?.let { return Futures.immediateFuture(LibraryResult.ofItem(it, null)) }
      val found = find(mediaId, null)
        ?: return Futures.immediateFuture(LibraryResult.ofError(SessionError.ERROR_BAD_VALUE))
      return Futures.immediateFuture(LibraryResult.ofItem(line(found.first), null))
    }

    // Asked to play with nothing in hand, as a car does when it is
    // started and this was the last thing heard in it: what is first
    // under Next plays, and what follows it there after it. Found in
    // use: it played on the way out, and not on the way back.
    override fun onPlaybackResumption(
      mediaSession: MediaSession,
      controller: MediaSession.ControllerInfo,
      isForPlayback: Boolean
    ): ListenableFuture<MediaSession.MediaItemsWithStartPosition> {
      // Asked only what it would be, nothing is said: saying sets it up to play.
      val picked = (if (isForPlayback) chosen(MediaItem.Builder().setMediaId("").build()) else null)
        ?: return Futures.immediateFailedFuture(UnsupportedOperationException())
      return Futures.immediateFuture(MediaSession.MediaItemsWithStartPosition(listOf(picked.first), 0, picked.second))
    }

    // The page hands over an item whole, address and all. A car names
    // one by its key, or asks for something by name: what it means is
    // looked up in what the app wrote down.
    override fun onAddMediaItems(
      mediaSession: MediaSession,
      controller: MediaSession.ControllerInfo,
      mediaItems: MutableList<MediaItem>
    ): ListenableFuture<MutableList<MediaItem>> =
      Futures.immediateFuture(mediaItems.mapNotNull { if (it.localConfiguration != null) it else chosen(it)?.first }.toMutableList())

    override fun onSetMediaItems(
      mediaSession: MediaSession,
      controller: MediaSession.ControllerInfo,
      mediaItems: MutableList<MediaItem>,
      startIndex: Int,
      startPositionMs: Long
    ): ListenableFuture<MediaSession.MediaItemsWithStartPosition> {
      if (mediaItems.all { it.localConfiguration != null }) {
        return Futures.immediateFuture(MediaSession.MediaItemsWithStartPosition(mediaItems, startIndex, startPositionMs))
      }
      val picked = mediaItems.getOrNull(maxOf(0, startIndex))?.let { chosen(it) }
        ?: return Futures.immediateFuture(MediaSession.MediaItemsWithStartPosition(emptyList(), 0, 0))
      return Futures.immediateFuture(MediaSession.MediaItemsWithStartPosition(listOf(picked.first), 0, picked.second))
    }
  }

  // ---- The car's list, as the app last wrote it (Shell::for_car) --------

  private var car = JSONObject()
  private var carRead = 0L
  // The list each thing was last shown in, so that what follows it in
  // that list is what plays after it.
  private val shownIn = HashMap<String, String>()

  private fun carList(): JSONObject {
    val file = File(dataDir, CAR)
    val written = file.lastModified()
    if (written != carRead) {
      car = try { JSONObject(file.readText()) } catch (e: Exception) { JSONObject() }
      carRead = written
    }
    return car
  }

  private fun entries(list: JSONArray?): List<JSONObject> =
    if (list == null) emptyList() else (0 until list.length()).mapNotNull { list.optJSONObject(it) }

  private fun shelves(): List<JSONObject> = entries(carList().optJSONArray("shelves"))

  // The things in one of the lists a car can open, or null if it is not one of entries.
  private fun listOf(parent: String): List<JSONObject>? = when {
    parent == NEXT -> entries(carList().optJSONArray("next"))
    parent == HELD -> entries(carList().optJSONArray("held"))
    parent.startsWith("feed/") -> shelves().flatMap { entries(it.optJSONArray("feeds")) }
      .firstOrNull { "feed/" + it.optString("id") == parent }?.let { entries(it.optJSONArray("entries")) }
    else -> null
  }

  private fun folder(id: String, title: String, cover: String?): MediaItem {
    val about = MediaMetadata.Builder()
      .setTitle(title)
      .setIsBrowsable(true)
      .setIsPlayable(false)
      .setMediaType(MediaMetadata.MEDIA_TYPE_FOLDER_PODCASTS)
    picture(cover)?.let { about.setArtworkData(it, MediaMetadata.PICTURE_TYPE_FRONT_COVER) }
    return MediaItem.Builder().setMediaId(id).setMediaMetadata(about.build()).build()
  }

  private fun picture(path: String?): ByteArray? =
    try { path?.let { File(it) }?.takeIf { it.isFile && it.length() < 400_000 }?.readBytes() } catch (e: Exception) { null }

  private fun coverOf(feed: String): String? = shelves().flatMap { entries(it.optJSONArray("feeds")) }
    .firstOrNull { it.optString("id") == feed }?.optString("cover")?.takeIf { it.isNotBlank() && it != "null" }

  // One thing as a line to choose: no address, which only the player needs.
  private fun line(e: JSONObject): MediaItem = MediaItem.Builder()
    .setMediaId(e.optString("key"))
    .setMediaMetadata(
      MediaMetadata.Builder()
        .setTitle(e.optString("title"))
        .setArtist(e.optString("feedTitle"))
        .setIsBrowsable(false)
        .setIsPlayable(true)
        .setMediaType(MediaMetadata.MEDIA_TYPE_PODCAST_EPISODE)
        .build()
    )
    .build()

  private fun children(parent: String): List<MediaItem> {
    listOf(parent)?.let { list ->
      list.forEach { shownIn[it.optString("key")] = parent }
      return list.map { line(it) }
    }
    return when {
      parent == ROOT -> listOf(
        folder(NEXT, "Next", null),
        folder(SHELVES, "Shelves", null),
        folder(HELD, "On this phone", null)
      )
      parent == SHELVES -> shelves().filter { it.optJSONArray("feeds")?.length() ?: 0 > 0 }
        .map { folder("shelf/" + it.optString("id"), it.optString("name"), null) }
      parent.startsWith("shelf/") -> shelves().firstOrNull { "shelf/" + it.optString("id") == parent }
        ?.let { entries(it.optJSONArray("feeds")) }.orEmpty()
        .map { folder("feed/" + it.optString("id"), it.optString("title"), it.optString("cover").takeIf { c -> c.isNotBlank() && c != "null" }) }
      else -> emptyList()
    }
  }

  // One thing by its key, and the list it is taken to be in: the one it
  // was last shown in, or else the first that holds it.
  private fun find(key: String, words: String?): Pair<JSONObject, List<JSONObject>>? {
    val lists = ArrayList<List<JSONObject>>()
    shownIn[key]?.let { listOf(it) }?.let { lists.add(it) }
    listOf(NEXT)?.let { lists.add(it) }
    shelves().flatMap { entries(it.optJSONArray("feeds")) }.forEach { lists.add(entries(it.optJSONArray("entries"))) }
    listOf(HELD)?.let { lists.add(it) }
    if (key.isNotBlank()) {
      for (list in lists) list.firstOrNull { it.optString("key") == key }?.let { return Pair(it, list) }
      return null
    }
    // Asked for by name, as "play something on Foolscap" is: the first
    // whose name or feed has those words, or else whatever is next.
    val wanted = words?.trim()?.lowercase().orEmpty()
    if (wanted.isNotEmpty()) {
      for (list in lists) list.firstOrNull {
        it.optString("title").lowercase().contains(wanted) || it.optString("feedTitle").lowercase().contains(wanted)
      }?.let { return Pair(it, list) }
    }
    return lists.firstOrNull { it.isNotEmpty() }?.let { Pair(it.first(), it) }
  }

  // What a car chose, ready to play, and where to begin it. What follows
  // it in its list plays after it: nobody driving should have to choose
  // again. Where the one before had got to is written down first.
  private fun chosen(asked: MediaItem): Pair<MediaItem, Long>? {
    val (e, list) = find(asked.mediaId, asked.requestMetadata.searchQuery) ?: return null
    val p = session?.player
    val was = p?.currentMediaItem?.mediaId
    if (p != null && !was.isNullOrBlank() && was != e.optString("key") && p.playbackState != Player.STATE_ENDED) {
      parted.removeAll { it.optString("key") == was }
      parted.add(JSONObject().put("key", was).put("position", p.currentPosition))
    }
    loopA = 0
    loopB = -1
    handler.removeCallbacks(loopTick)
    skipping.back = e.optLong("back", 10_000)
    skipping.forward = e.optLong("forward", 30_000)
    p?.repeatMode = Player.REPEAT_MODE_OFF
    p?.playbackParameters = PlaybackParameters(e.optDouble("speed", 1.0).toFloat(), 1f)
    after.clear()
    list.drop(list.indexOf(e) + 1).take(10).forEach {
      after.add(
        JSONObject().put("url", it.optString("url")).put("key", it.optString("key"))
          .put("title", it.optString("title")).put("artist", it.optString("feedTitle"))
          .put("position", it.optLong("position", 0)).put("speed", it.optDouble("speed", 1.0))
          .put("a", it.optLong("back", 10_000)).put("b", it.optLong("forward", 30_000))
      )
    }
    val url = e.optString("url")
    val about = MediaMetadata.Builder().setTitle(e.optString("title")).setArtist(e.optString("feedTitle"))
      .setMediaType(MediaMetadata.MEDIA_TYPE_PODCAST_EPISODE)
    picture(coverOf(e.optString("feed")))?.let { about.setArtworkData(it, MediaMetadata.PICTURE_TYPE_FRONT_COVER) }
    val item = MediaItem.Builder()
      .setMediaId(e.optString("key"))
      .setUri(if (url.startsWith("/")) Uri.fromFile(File(url)) else Uri.parse(url))
      .setMediaMetadata(about.build())
      .build()
    return Pair(item, e.optLong("position", 0))
  }

  override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaLibrarySession? = session

  override fun onDestroy() {
    noteLeft()
    handler.removeCallbacksAndMessages(null)
    session?.run {
      player.release()
      release()
    }
    session = null
    super.onDestroy()
  }
}
