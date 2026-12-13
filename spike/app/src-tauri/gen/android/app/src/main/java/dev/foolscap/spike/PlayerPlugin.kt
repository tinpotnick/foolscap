package dev.foolscap.spike

import android.Manifest
import android.app.Activity
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import android.webkit.WebView
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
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

@InvokeArg
class PlayerArgs {
  var url: String? = null
  var title: String? = null
  var artist: String? = null
  var position: Long? = null // milliseconds
  var speed: Float? = null
  var a: Long? = null        // repeat from, milliseconds
  var b: Long? = null        // repeat to; absent or negative turns repeat off
}

// What the interface talks to. It holds a controller for PlaybackService
// and passes requests on; the service does the playing and outlives the
// screen.
@TauriPlugin
class PlayerPlugin(private val activity: Activity) : Plugin(activity) {
  private var controller: MediaController? = null
  private var loopA = 0L
  private var loopB = -1L
  private var lastError: String? = null

  override fun load(webView: WebView) {
    if (Build.VERSION.SDK_INT >= 33 &&
      ContextCompat.checkSelfPermission(activity, Manifest.permission.POST_NOTIFICATIONS)
      != PackageManager.PERMISSION_GRANTED
    ) {
      ActivityCompat.requestPermissions(activity, arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
    }
    val token = SessionToken(activity, ComponentName(activity, PlaybackService::class.java))
    val future = MediaController.Builder(activity, token).buildAsync()
    future.addListener({
      try {
        val c = future.get()
        c.addListener(object : Player.Listener {
          override fun onPlayerError(error: androidx.media3.common.PlaybackException) {
            lastError = error.errorCodeName + ": " + (error.cause?.message ?: error.message)
          }
        })
        controller = c
        testHook(activity.intent)
      } catch (e: Exception) {
        lastError = "could not reach the player: " + e.message
      }
    }, ContextCompat.getMainExecutor(activity))
  }

  override fun onNewIntent(intent: Intent) {
    testHook(intent)
  }

  // Spike only: lets a test drive the player with no hands on the screen.
  //   adb shell am start -n dev.foolscap.spike/.MainActivity --es autoplay <url>
  //   ... --ef speed 1.5      ... --el loopA 60000 --el loopB 65000
  private fun testHook(intent: Intent?) {
    if (intent == null) return
    intent.getStringExtra("autoplay")?.let { start(it, "Test episode", "Foolscap spike", 0) }
    if (intent.hasExtra("speed")) setSpeed(intent.getFloatExtra("speed", 1f))
    if (intent.hasExtra("loopB")) {
      setLoop(intent.getLongExtra("loopA", 0), intent.getLongExtra("loopB", -1))
    }
  }

  private fun start(url: String, title: String?, artist: String?, position: Long) {
    val c = controller ?: return
    lastError = null
    setLoop(0, -1)
    val item = MediaItem.Builder()
      .setUri(url)
      .setMediaMetadata(
        MediaMetadata.Builder().setTitle(title ?: url).setArtist(artist ?: "").build()
      )
      .build()
    c.setMediaItem(item, position)
    c.prepare()
    c.play()
  }

  private fun setSpeed(speed: Float) {
    // Pitch stays at 1: faster or slower without the voice rising or falling.
    controller?.playbackParameters = PlaybackParameters(speed, 1f)
  }

  private fun setLoop(a: Long, b: Long) {
    loopA = a
    loopB = b
    val args = Bundle()
    args.putLong(PlaybackService.LOOP_A, a)
    args.putLong(PlaybackService.LOOP_B, b)
    controller?.sendCustomCommand(SessionCommand(PlaybackService.LOOP, Bundle.EMPTY), args)
  }

  private fun state(): JSObject {
    val s = JSObject()
    val c = controller
    s.put("connected", c != null)
    if (c != null) {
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
      s.put("buffered", c.bufferedPosition)
      s.put("speed", c.playbackParameters.speed.toDouble())
      s.put("title", c.mediaMetadata.title?.toString())
    }
    s.put("loopA", loopA)
    s.put("loopB", loopB)
    s.put("error", lastError)
    return s
  }

  // The controller may only be touched from the main thread.
  private fun onMain(invoke: Invoke, work: (PlayerArgs) -> Unit) {
    val args = invoke.parseArgs(PlayerArgs::class.java)
    activity.runOnUiThread {
      try {
        if (controller == null) {
          invoke.reject("the player is not ready yet")
        } else {
          work(args)
          invoke.resolve(state())
        }
      } catch (e: Exception) {
        invoke.reject(e.message ?: e.toString())
      }
    }
  }

  @Command
  fun load(invoke: Invoke) = onMain(invoke) { a ->
    start(a.url ?: throw IllegalArgumentException("no address given"), a.title, a.artist, a.position ?: 0)
  }

  @Command
  fun play(invoke: Invoke) = onMain(invoke) { controller?.play() }

  @Command
  fun pause(invoke: Invoke) = onMain(invoke) { controller?.pause() }

  @Command
  fun seek(invoke: Invoke) = onMain(invoke) { a -> controller?.seekTo(maxOf(0, a.position ?: 0)) }

  @Command
  fun speed(invoke: Invoke) = onMain(invoke) { a -> setSpeed(a.speed ?: 1f) }

  @Command
  fun loop(invoke: Invoke) = onMain(invoke) { a -> setLoop(a.a ?: 0, a.b ?: -1) }

  @Command
  fun state(invoke: Invoke) = onMain(invoke) { }
}
