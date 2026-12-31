package uk.co.tinpot.foolscap

import android.content.ComponentName
import android.content.Context
import android.media.browse.MediaBrowser
import android.media.session.MediaController
import android.media.session.PlaybackState
import android.util.Log

// Asks the player what a car would ask it, and writes the answers to the
// phone's log. A car is not always to hand, and its screen says little
// when something is wrong. Only in a development build, and only when
// asked for:
//
//   adb shell am start -n uk.co.tinpot.foolscap/.MainActivity --ez car-check true
//   adb logcat -s FoolscapCar
//
// With `--ez car-play true` as well it then presses play, as a car does
// when it is started, and says what the player makes of that. Sound
// comes out of the phone: stop it with `adb shell media dispatch pause`.
object CarCheck {
  private const val TAG = "FoolscapCar"
  private var browser: MediaBrowser? = null

  fun run(context: Context, play: Boolean = false) {
    browser?.disconnect()
    val app = context.applicationContext
    val service = ComponentName(app, PlaybackService::class.java)
    browser = MediaBrowser(app, service, object : MediaBrowser.ConnectionCallback() {
      override fun onConnected() {
        val b = browser ?: return
        Log.i(TAG, "let in; the top is \"${b.root}\"")
        look(b, b.root, 0)
        if (play) {
          val controller = MediaController(app, b.sessionToken)
          controller.registerCallback(object : MediaController.Callback() {
            override fun onPlaybackStateChanged(state: PlaybackState?) {
              Log.i(TAG, "the player is ${if (state?.state == PlaybackState.STATE_PLAYING) "playing" else "not playing (${state?.state})"}: " +
                "\"${controller.metadata?.description?.title ?: "nothing"}\" at ${(state?.position ?: 0) / 1000}s")
            }
          })
          Log.i(TAG, "pressing play; in hand: \"${controller.metadata?.description?.title ?: "nothing"}\"")
          controller.transportControls.play()
        }
      }
      override fun onConnectionFailed() { Log.i(TAG, "refused: the player would not let a browser in") }
      override fun onConnectionSuspended() { Log.i(TAG, "the player went away") }
    }, null)
    Log.i(TAG, "asking the player, as a car would")
    browser?.connect()
  }

  // What is in one list, and in the first list inside it, three deep.
  private fun look(b: MediaBrowser, parent: String, depth: Int) {
    b.subscribe(parent, object : MediaBrowser.SubscriptionCallback() {
      override fun onChildrenLoaded(parentId: String, children: MutableList<MediaBrowser.MediaItem>) {
        b.unsubscribe(parentId)
        val pictures = children.count { it.description.iconBitmap != null || it.description.iconUri != null }
        Log.i(TAG, "\"$parentId\" holds ${children.size}, $pictures with a picture: " +
          children.take(4).joinToString { (if (it.isBrowsable) "[" else "") + it.description.title + (if (it.isBrowsable) "]" else "") })
        if (depth == 0) children.filter { it.isBrowsable }.forEach { c -> c.mediaId?.let { look(b, it, 1) } }
        else if (depth < 3) children.firstOrNull { it.isBrowsable }?.mediaId?.let { look(b, it, depth + 1) }
      }
      override fun onError(parentId: String) { Log.i(TAG, "\"$parentId\" could not be listed") }
    })
  }
}
