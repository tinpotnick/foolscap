package dev.foolscap.app

import android.content.Intent
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONObject

class MainActivity : TauriActivity() {
  private var page: WebView? = null

  // How much of the top and bottom of the screen the phone's own bars
  // cover, in the page's units. The page asks when it starts, and is told
  // when it changes.
  @Volatile private var top = 0
  @Volatile private var bottom = 0

  inner class Device {
    @JavascriptInterface fun top(): Int = top
    @JavascriptInterface fun bottom(): Int = bottom
    // A link the app was opened with, asked for once the page has started.
    @JavascriptInterface fun link(): String? { val it = waiting; waiting = null; return it }
    // How often to wake the app when it is closed, in minutes; 0 is never.
    @JavascriptInterface fun background(minutes: Double) { Background.plan(applicationContext, minutes.toLong()) }
  }

  // A link to a feed pressed somewhere else, or text shared to the app
  // (SPEC.md §6.3). The page works out the address and shows it; nothing
  // is followed here.
  @Volatile private var waiting: String? = null

  private fun take(intent: Intent?) {
    val text = when (intent?.action) {
      Intent.ACTION_VIEW -> intent.dataString
      Intent.ACTION_SEND -> intent.getStringExtra(Intent.EXTRA_TEXT)
      else -> null
    } ?: return
    waiting = text
    // If the page is up it takes it now; if not, it asks when it starts.
    val view = page ?: return
    view.post {
      view.evaluateJavascript("Boolean(window.foolscapOpen) && (window.foolscapOpen(${JSONObject.quote(text)}), true)") { took ->
        if (took == "true") waiting = null
      }
    }
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    setIntent(intent)
    take(intent)
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    take(intent)
    Core.watch(applicationContext)
    // The phone's own way back is put to the page, which knows what is
    // open and steps out of it. From the first screen there is nothing to
    // step out of, and the app is put behind the others without being
    // closed, so that what is playing plays on. Added last, so asked first.
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      override fun handleOnBackPressed() {
        val view = page
        if (view == null) moveTaskToBack(true)
        else view.evaluateJavascript("Boolean(window.foolscapBack && window.foolscapBack())") { went ->
          if (went != "true") moveTaskToBack(true)
        }
      }
    })
  }

  override fun onWebViewCreate(webView: WebView) {
    page = webView
    webView.addJavascriptInterface(Device(), "FoolscapDevice")
    ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
      val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      val density = resources.displayMetrics.density
      top = Math.round(bars.top / density)
      bottom = Math.round(bars.bottom / density)
      (view as WebView).evaluateJavascript("window.foolscapSafe && window.foolscapSafe($top, $bottom)", null)
      insets
    }
  }
}
