package dev.foolscap.app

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
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import androidx.media3.session.SessionCommand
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
// this service to, through PlayerPlugin.
@OptIn(UnstableApi::class)
class PlaybackService : MediaSessionService() {
  companion object {
    const val LOOP = "dev.foolscap.app.LOOP"
    const val SKIPS = "dev.foolscap.app.SKIPS"
    const val SLEEP = "dev.foolscap.app.SLEEP"
    const val AFTER = "dev.foolscap.app.AFTER"
    const val FORGET = "dev.foolscap.app.FORGET"
    const val LIST = "list"
    const val AGAIN = "again"
    const val A = "a"
    const val B = "b"
    const val LEFT = "playing.json"
    const val FADE = 6000L
  }

  private var session: MediaSession? = null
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
    val builder = MediaSession.Builder(this, skipping)
      .setCallback(Callback())
      .setMediaButtonPreferences(buttons)
    if (open != null) {
      builder.setSessionActivity(
        PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE)
      )
    }
    session = builder.build()
    handler.postDelayed(leftTick, 5000)
  }

  private inner class Callback : MediaSession.Callback {
    override fun onConnect(
      session: MediaSession,
      controller: MediaSession.ControllerInfo
    ): MediaSession.ConnectionResult =
      MediaSession.ConnectionResult.AcceptedResultBuilder(session)
        .setAvailableSessionCommands(
          MediaSession.ConnectionResult.DEFAULT_SESSION_COMMANDS.buildUpon()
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
        FORGET -> done.clear()
        else -> return super.onCustomCommand(session, controller, customCommand, args)
      }
      return Futures.immediateFuture(SessionResult(SessionResult.RESULT_SUCCESS))
    }
  }

  override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = session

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
