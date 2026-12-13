package dev.foolscap.app

import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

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
  }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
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
