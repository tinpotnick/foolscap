package uk.co.tinpot.foolscap

import android.Manifest
import android.app.Activity
import android.content.ComponentName
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.webkit.WebView
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.PlaybackParameters
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionCommand
import androidx.media3.session.SessionToken
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import org.json.JSONObject

@InvokeArg
class PlayerArgs {
  var url: String? = null    // a web address, or the path of a file on this device
  var key: String? = null    // the entry, so that the page can be told what is playing
  var title: String? = null
  var artist: String? = null
  var position: Long? = null // milliseconds
  var speed: Float? = null
  var a: Long? = null        // repeat from; skip back; sleep after. Milliseconds
  var b: Long? = null        // repeat to (absent or negative: off); skip forward
  var list: String? = null   // what follows: a JSON list of things as `load` takes them
  var again: Boolean? = null // or the same one once more
}

// What the page talks to (app/ui/phone-audio.js). It holds a controller
// for PlaybackService and passes requests on; the service does the playing
// and outlives the screen. The page is told whenever anything changes.
@TauriPlugin
class PlayerPlugin(private val activity: Activity) : Plugin(activity) {
  private var controller: MediaController? = null
  private var page: WebView? = null
  private var loopA = 0L
  private var loopB = -1L
  private var lastError: String? = null
  private var rounds = 0 // times something has been played through and begun again

  override fun load(webView: WebView) {
    page = webView
    connect()
  }

  // Things waiting for the player to be reached, and whether it is
  // being reached for now.
  private val waiting = ArrayList<() -> Unit>()
  private var connecting = false

  // Reach the player, starting it if it is not running. The phone may
  // stop the player's process when nothing has played for a while (it
  // does overnight); the link to it is then dead, and everything asked
  // through it is silently dropped. So a dead link is seen and made
  // again, here and before anything is asked (onMain).
  private fun connect() {
    if (connecting) return
    connecting = true
    controller?.let { old -> try { old.release() } catch (e: Exception) { } }
    controller = null
    val token = SessionToken(activity, ComponentName(activity, PlaybackService::class.java))
    val future = MediaController.Builder(activity, token)
      .setListener(object : MediaController.Listener {
        override fun onDisconnected(gone: MediaController) {
          if (controller === gone) controller = null
          tell()
        }
      })
      .buildAsync()
    future.addListener({
      connecting = false
      try {
        val c = future.get()
        c.addListener(object : Player.Listener {
          override fun onPlayerError(error: PlaybackException) {
            lastError = error.errorCodeName + ": " + (error.cause?.message ?: error.message)
          }
          override fun onPositionDiscontinuity(old: Player.PositionInfo, new: Player.PositionInfo, reason: Int) {
            if (reason == Player.DISCONTINUITY_REASON_AUTO_TRANSITION) rounds += 1
          }
          override fun onEvents(player: Player, events: Player.Events) = tell()
        })
        controller = c
        lastError = null
        tell()
      } catch (e: Exception) {
        lastError = "could not reach the player: " + e.message
      }
      val were = ArrayList(waiting)
      waiting.clear()
      were.forEach { it() }
    }, ContextCompat.getMainExecutor(activity))
  }

  private fun tell() {
    page?.evaluateJavascript("window.foolscapPlayer && window.foolscapPlayer(${state()})", null)
  }

  // The controls live in a notification, so the first time something is
  // played is the time to ask for leave to show one.
  private fun askToNotify() {
    if (Build.VERSION.SDK_INT >= 33 &&
      ContextCompat.checkSelfPermission(activity, Manifest.permission.POST_NOTIFICATIONS)
      != PackageManager.PERMISSION_GRANTED
    ) {
      ActivityCompat.requestPermissions(activity, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
    }
  }

  private fun custom(action: String, a: Long, b: Long) {
    val args = Bundle()
    args.putLong(PlaybackService.A, a)
    args.putLong(PlaybackService.B, b)
    controller?.sendCustomCommand(SessionCommand(action, Bundle.EMPTY), args)
  }

  private fun setLoop(a: Long, b: Long) {
    loopA = a
    loopB = b
    custom(PlaybackService.LOOP, a, b)
  }

  // What the service is to go on to by itself, or nothing.
  private fun setAfter(list: String, again: Boolean) {
    val args = Bundle()
    args.putString(PlaybackService.LIST, list)
    args.putBoolean(PlaybackService.AGAIN, again)
    controller?.sendCustomCommand(SessionCommand(PlaybackService.AFTER, Bundle.EMPTY), args)
  }

  private fun start(args: PlayerArgs) {
    val c = controller ?: return
    val url = args.url ?: throw IllegalArgumentException("no address given")
    askToNotify()
    lastError = null
    setLoop(0, -1)
    setAfter("[]", false) // what followed the last thing does not follow this; the page says again
    custom(PlaybackService.SKIPS, args.a ?: 10_000, args.b ?: 30_000)
    val item = MediaItem.Builder()
      .setMediaId(args.key ?: "")
      .setUri(if (url.startsWith("/")) Uri.fromFile(File(url)) else Uri.parse(url))
      .setMediaMetadata(
        MediaMetadata.Builder().setTitle(args.title ?: "").setArtist(args.artist ?: "").build()
      )
      .build()
    // Pitch stays at 1: faster or slower without the voice rising or falling.
    c.playbackParameters = PlaybackParameters(args.speed ?: 1f, 1f)
    c.setMediaItem(item, args.position ?: 0)
    c.prepare()
    c.play()
  }

  private fun state(): JSObject {
    val s = JSObject()
    val c = controller
    s.put("connected", c?.isConnected == true)
    if (c != null && c.isConnected) {
      s.put("key", c.currentMediaItem?.mediaId ?: "")
      s.put("playing", c.isPlaying)
      s.put("wantsToPlay", c.playWhenReady)
      s.put(
        "stage",
        when (c.playbackState) {
          Player.STATE_BUFFERING -> "loading"
          Player.STATE_READY -> "ready"
          Player.STATE_ENDED -> "ended"
          else -> "idle"
        }
      )
      s.put("position", c.currentPosition)
      s.put("duration", if (c.duration < 0) -1 else c.duration)
      s.put("speed", c.playbackParameters.speed.toDouble())
    }
    s.put("rounds", rounds)
    s.put("loopA", loopA)
    s.put("loopB", loopB)
    s.put("error", lastError)
    return s
  }

  // The controller may only be touched from the main thread.
  private fun onMain(invoke: Invoke, work: (PlayerArgs) -> Unit) {
    val args = invoke.parseArgs(PlayerArgs::class.java)
    val run = {
      try {
        if (controller?.isConnected != true) {
          invoke.reject("the player could not be reached")
        } else {
          work(args)
          invoke.resolve(state())
        }
      } catch (e: Exception) {
        invoke.reject(e.message ?: e.toString())
      }
    }
    activity.runOnUiThread {
      if (controller?.isConnected == true) run()
      else {
        // The link is dead or not made yet: make it, then do what was asked.
        waiting.add(run)
        connect()
      }
    }
  }

  @Command
  fun load(invoke: Invoke) = onMain(invoke) { a -> start(a) }

  @Command
  fun play(invoke: Invoke) = onMain(invoke) { controller?.play() }

  @Command
  fun pause(invoke: Invoke) = onMain(invoke) { controller?.pause() }

  @Command
  fun seek(invoke: Invoke) = onMain(invoke) { a -> controller?.seekTo(maxOf(0, a.position ?: 0)) }

  @Command
  fun speed(invoke: Invoke) = onMain(invoke) { a ->
    controller?.playbackParameters = PlaybackParameters(a.speed ?: 1f, 1f)
  }

  @Command
  fun loop(invoke: Invoke) = onMain(invoke) { a -> setLoop(a.a ?: 0, a.b ?: -1) }

  @Command
  fun sleep(invoke: Invoke) = onMain(invoke) { a -> custom(PlaybackService.SLEEP, a.a ?: -1, 0) }

  @Command
  fun after(invoke: Invoke) = onMain(invoke) { a -> setAfter(a.list ?: "[]", a.again ?: false) }

  @Command
  fun state(invoke: Invoke) = onMain(invoke) { }

  // What the player wrote down about where it had got to, while the app
  // may not have been there to be told. Read once.
  @Command
  fun left(invoke: Invoke) {
    activity.runOnUiThread {
      val c = controller
      if (c == null) {
        invoke.reject("the player is not ready yet")
        return@runOnUiThread
      }
      val out = JSObject()
      try {
        val file = File(activity.filesDir, PlaybackService.LEFT)
        if (file.isFile) {
          val words = JSONObject(file.readText())
          file.delete()
          out.put("key", words.getString("key"))
          out.put("position", words.getLong("position"))
          out.put("ended", words.getBoolean("ended"))
          out.put("done", words.optJSONArray("done") ?: org.json.JSONArray())
          out.put("parted", words.optJSONArray("parted") ?: org.json.JSONArray())
        }
      } catch (e: Exception) {
        // Nothing was left, or it could not be read; either way there is nothing to record.
      }
      // Those it finished are told once.
      c.sendCustomCommand(SessionCommand(PlaybackService.FORGET, Bundle.EMPTY), Bundle.EMPTY)
      invoke.resolve(out)
    }
  }
}
