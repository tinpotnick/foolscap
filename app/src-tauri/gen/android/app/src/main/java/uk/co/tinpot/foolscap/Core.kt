package uk.co.tinpot.foolscap

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.util.Log
import androidx.work.Constraints
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.NetworkType
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.Worker
import androidx.work.WorkerParameters
import java.util.concurrent.TimeUnit

// The app's own code, asked without the window (src/lib.rs, `phone`).
object Core {
  init { System.loadLibrary("foolscap_app_lib") }

  // One round of looking for new things and downloading, in this store.
  // Says whether it was done: not while the window is open, where the
  // same work goes on by itself.
  external fun round(dir: String, metered: Boolean): Boolean
  // Whether the connection is paid for by the amount used.
  external fun connection(metered: Boolean)

  // Tell the app's own code about the connection whenever it changes.
  fun watch(context: Context) {
    val network = context.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
    try {
      network.registerDefaultNetworkCallback(object : ConnectivityManager.NetworkCallback() {
        override fun onCapabilitiesChanged(which: Network, has: NetworkCapabilities) {
          connection(!has.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED))
        }
      })
    } catch (e: RuntimeException) {
      // Not told: nothing is held back.
    }
  }
}

// With the app closed, the phone wakes it now and then when there is a
// connection (SPEC.md 9.4). Nothing is shown.
class Background(context: Context, params: WorkerParameters) : Worker(context, params) {
  override fun doWork(): Result {
    val network = applicationContext.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager
    val began = System.currentTimeMillis()
    val done = Core.round(applicationContext.dataDir.absolutePath, network.isActiveNetworkMetered)
    Log.i("Foolscap", if (done) "looked with the app closed, in ${System.currentTimeMillis() - began} ms" else "the app is open: left to it")
    return Result.success()
  }

  companion object {
    private const val NAME = "look"

    // As often as this device is set to look; never, if it is set to never.
    // The phone allows no oftener than every quarter of an hour.
    fun plan(context: Context, minutes: Long) {
      val work = WorkManager.getInstance(context.applicationContext)
      if (minutes <= 0) {
        work.cancelUniqueWork(NAME)
        return
      }
      val request = PeriodicWorkRequestBuilder<Background>(maxOf(minutes, 15), TimeUnit.MINUTES)
        .setConstraints(Constraints.Builder().setRequiredNetworkType(NetworkType.CONNECTED).build())
        .build()
      work.enqueueUniquePeriodicWork(NAME, ExistingPeriodicWorkPolicy.UPDATE, request)
    }
  }
}
