package uk.co.tinpot.foolscap

import android.content.Intent
import androidx.activity.result.contract.ActivityResultContracts
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONObject
import com.journeyapps.barcodescanner.ScanContract
import com.journeyapps.barcodescanner.ScanOptions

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
    // Ask leave to reach other devices on the wi-fi, where the phone
    // requires it (Android 17 and on). The page is told the answer
    // through window.foolscapNetwork. Older phones need no leave.
    @JavascriptInterface fun network() {
      runOnUiThread {
        val held = android.os.Build.VERSION.SDK_INT < 36 ||
          checkSelfPermission(LOCAL_NETWORK) == android.content.pm.PackageManager.PERMISSION_GRANTED
        if (held) networkAnswer(true)
        else try { networkAsker.launch(LOCAL_NETWORK) } catch (e: Exception) { networkAnswer(false) }
      }
    }
    // Open the camera to read a code.
    @JavascriptInterface fun scan() {
      runOnUiThread {
        try {
          scanner.launch(
            ScanOptions()
              .setDesiredBarcodeFormats(ScanOptions.QR_CODE)
              .setPrompt("Point at the code on your other device")
              .setBeepEnabled(false)
              .setOrientationLocked(true)
          )
        } catch (e: Exception) {
          page?.post { page?.evaluateJavascript("window.foolscapScanned && window.foolscapScanned(null)", null) }
        }
      }
    }
    // Save a file where the person chooses: the phone asks them. The
    // page is told how it went through window.foolscapSaved.
    @JavascriptInterface fun save(name: String, kind: String, text: String) {
      runOnUiThread {
        saving = text
        try { saver.launch(Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType(kind).putExtra(Intent.EXTRA_TITLE, name)) }
        catch (e: Exception) { saving = null; saved(false, "this phone has nowhere to save a file to") }
      }
    }
  }

  private val LOCAL_NETWORK = "android.permission.ACCESS_LOCAL_NETWORK"
  private val networkAsker = registerForActivityResult(ActivityResultContracts.RequestPermission()) { granted -> networkAnswer(granted) }
  private fun networkAnswer(granted: Boolean) {
    page?.post { page?.evaluateJavascript("window.foolscapNetwork && window.foolscapNetwork($granted)", null) }
  }

  // Read the code another device shows (SPEC.md §8.2). The phone asks
  // leave to use the camera the first time. What is read is handed to
  // the page as any link is; the page asks before anything is joined.
  private val scanner = registerForActivityResult(ScanContract()) { result ->
    val text = result.contents
    page?.post {
      page?.evaluateJavascript("window.foolscapScanned && window.foolscapScanned(${if (text == null) "null" else JSONObject.quote(text)})", null)
    }
  }

  // What is being saved, held while the person chooses where.
  private var saving: String? = null
  private val saver = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
    val text = saving
    saving = null
    val to = result.data?.data
    if (text == null || to == null) saved(false, "")
    else try {
      contentResolver.openOutputStream(to, "wt")!!.use { it.write(text.toByteArray()) }
      saved(true, "")
    } catch (e: Exception) {
      saved(false, "the file could not be written there")
    }
  }

  private fun saved(done: Boolean, why: String) {
    page?.post { page?.evaluateJavascript("window.foolscapSaved && window.foolscapSaved($done, ${JSONObject.quote(why)})", null) }
  }

  // A link to a feed pressed somewhere else, or text shared to the app
  // (SPEC.md §6.3). The page works out the address and shows it; nothing
  // is followed here.
  @Volatile private var waiting: String? = null

  private fun take(intent: Intent?) {
    // Development: ask the player what a car would (CarCheck.kt).
    if (BuildConfig.DEBUG && intent?.getBooleanExtra("car-check", false) == true) CarCheck.run(this, intent.getBooleanExtra("car-play", false))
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
