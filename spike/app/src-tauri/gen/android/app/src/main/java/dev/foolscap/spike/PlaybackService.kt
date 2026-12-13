package dev.foolscap.spike

import android.app.PendingIntent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import androidx.annotation.OptIn
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.ForwardingPlayer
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

// The player proper. It runs as a media service, so it keeps going when the
// app is off the screen, owns the lock-screen controls, and answers
// headphone and car buttons. The interface never plays anything itself; it
// only asks this service to (through PlayerPlugin).
@OptIn(UnstableApi::class)
class PlaybackService : MediaSessionService() {
  companion object {
    const val LOOP = "dev.foolscap.spike.LOOP"
    const val LOOP_A = "a"
    const val LOOP_B = "b"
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

  // "Next" and "previous" from headphones, a car or a watch mean skip
  // forward and skip back in a podcast player, not another episode.
  private class SkippingPlayer(player: Player) : ForwardingPlayer(player) {
    private val extra = Player.Commands.Builder()
      .addAll(Player.COMMAND_SEEK_TO_NEXT, Player.COMMAND_SEEK_TO_PREVIOUS)
      .build()

    override fun getAvailableCommands(): Player.Commands =
      super.getAvailableCommands().buildUpon().addAll(extra).build()

    override fun isCommandAvailable(command: Int): Boolean =
      extra.contains(command) || super.isCommandAvailable(command)

    override fun seekToNext() = seekForward()
    override fun seekToPrevious() = seekBack()
  }

  override fun onCreate() {
    super.onCreate()
    // Feeds often give an http address that redirects to https.
    val http = DefaultHttpDataSource.Factory()
      .setAllowCrossProtocolRedirects(true)
      .setUserAgent("Foolscap-spike")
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
      .setSeekBackIncrementMs(10_000)
      .setSeekForwardIncrementMs(30_000)
      .build()

    val open = packageManager.getLaunchIntentForPackage(packageName)
    val buttons = listOf(
      CommandButton.Builder(CommandButton.ICON_SKIP_BACK_10)
        .setPlayerCommand(Player.COMMAND_SEEK_BACK)
        .setDisplayName("Back 10 seconds")
        .build(),
      CommandButton.Builder(CommandButton.ICON_SKIP_FORWARD_30)
        .setPlayerCommand(Player.COMMAND_SEEK_FORWARD)
        .setDisplayName("Forward 30 seconds")
        .build()
    )
    val builder = MediaSession.Builder(this, SkippingPlayer(player))
      .setCallback(Callback())
      .setMediaButtonPreferences(buttons)
    if (open != null) {
      builder.setSessionActivity(
        PendingIntent.getActivity(this, 0, open, PendingIntent.FLAG_IMMUTABLE)
      )
    }
    session = builder.build()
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
            .build()
        )
        .build()

    override fun onCustomCommand(
      session: MediaSession,
      controller: MediaSession.ControllerInfo,
      customCommand: SessionCommand,
      args: Bundle
    ): ListenableFuture<SessionResult> {
      if (customCommand.customAction == LOOP) {
        loopA = args.getLong(LOOP_A, 0)
        loopB = args.getLong(LOOP_B, -1)
        handler.removeCallbacks(loopTick)
        if (loopB > loopA) handler.post(loopTick)
        return Futures.immediateFuture(SessionResult(SessionResult.RESULT_SUCCESS))
      }
      return super.onCustomCommand(session, controller, customCommand, args)
    }
  }

  override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = session

  override fun onDestroy() {
    handler.removeCallbacks(loopTick)
    session?.run {
      player.release()
      release()
    }
    session = null
    super.onDestroy()
  }
}
