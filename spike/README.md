# Playback spike

Throwaway Android app answering SPEC.md §9.1: can a Tauri app play audio
properly in the background?

**Answer so far: yes on the emulator, with one thing Tauri forces on the
design. Not yet tried on a real phone.**

- `foolscap-spike.apk`: debug build for real phones (arm64 and armv7).
- `app/`: the Tauri project.
  - `app/src-tauri/gen/android/app/src/main/java/dev/foolscap/spike/PlaybackService.kt`:
    the player. A Media3 media service; it owns the lock-screen controls
    and the headphone buttons.
  - `.../PlayerPlugin.kt`: what the page talks to. It passes requests to
    the service and reports where playback has got to.
  - `.../AndroidManifest.xml`: the permissions and the service entry.
  - `app/src-tauri/src/lib.rs`: forwards one command, `player`, to the
    plugin.
  - `app/src/`: the test page. It plays nothing itself.

## What was found

**The player must run in its own process.** When the app is swiped away
from the recent apps list, Tauri's shutdown brings the app's whole
process down (`pthread_mutex_lock called on a destroyed mutex`), and a
player in the same process dies with it mid-episode. With
`android:process=":playback"` on the service the player carries on, and
the page finds it still playing when the app is opened again. The player
is plain Kotlin and needs nothing from the Rust side, so this costs
nothing; it also means a fault in the page cannot stop the sound.

What follows from that for the real app: the player process cannot call
the Rust core. Whatever it needs to record (where playback stopped, that
an episode finished) it must hold itself and hand over when the app is
next open, or the core must be loadable there too. To be designed.

Other points:

- Feeds often give an `http` address that redirects to `https`. The
  player's default refuses that; it has to be allowed explicitly.
- "Next" and "previous" from headphones and cars arrive as track
  changes. The service turns them into skip forward and skip back.
- The page asks the player for its state twice a second. The real app
  should be told instead.

## Checked on the emulator (Android 16), 2026-12-13

All by command, reading what the system reports about the media session.
Nobody listened: the emulator has no sound output.

| Check | Result |
|---|---|
| Plays an episode from a real feed (BBC, `http` redirecting to `https`) | yes |
| App in the background, screen off, device forced into doze, 90 seconds | kept playing and kept loading |
| Pause, play, play/pause with the screen off | yes |
| Next and previous become +30s and −10s | yes |
| Fast-forward and rewind | yes |
| Speed 1.5 | 30.2s of episode in 20.0s |
| Repeat a stretch (60s to 65s), app in the background | stayed inside it over seven samples |
| Incoming call, not answered | paused, resumed when it stopped ringing |
| Incoming call, answered | paused, resumed on hanging up |
| Swiped away from recent apps while playing | kept playing (after the fix above) |
| App opened again | page showed the running episode at the right place |
| Notification | present, media style, marked as a playback service |

## Still to check, on a real phone

| Check | Result |
|---|---|
| It sounds right; speed changes do not change the pitch | |
| An hour with the screen off, on battery, on mobile data | |
| Lock-screen controls show and work; the two skip buttons appear | |
| Wired headphone button; Bluetooth headphone buttons | |
| Pulling headphones out pauses | |
| A car, or Android Auto | |
| Another app's sound (satnav, a notification) pauses and resumes | |
| A real phone call | |
| A phone maker's battery saver (Samsung, Xiaomi) leaves it alone | |
| Repeat a stretch sounds clean at the join | |

## Install

Phone connected by USB with USB debugging on:

    ~/Android/Sdk/platform-tools/adb install -r foolscap-spike.apk

Or copy the APK to the phone and open it. Allow notifications when asked;
the controls live in one.

## Rebuild

    cd app
    npm install
    export ANDROID_HOME=$HOME/Android/Sdk
    export NDK_HOME=$ANDROID_HOME/ndk/26.1.10909125
    export JAVA_HOME=$(ls -d ~/.jdks/jdk-21*)   # system Java is runtime-only
    export PATH=$JAVA_HOME/bin:$PATH
    npm run tauri android build -- --debug --apk --target aarch64 --target armv7

For the emulator use `--target x86_64`.

## Driving it without touching the screen

    adb shell am start -n dev.foolscap.spike/.MainActivity --es autoplay <address>
    adb shell am start -n dev.foolscap.spike/.MainActivity --ef speed 1.5
    adb shell am start -n dev.foolscap.spike/.MainActivity --el loopA 60000 --el loopB 65000
    adb shell cmd media_session dispatch pause     # play, next, previous, play-pause
    adb shell dumpsys media_session | grep -A30 dev.foolscap.spike

## The emulator

`emulator -avd foolscap-test -no-snapshot -gpu host`. Two things cost time:

- This machine's emulator crashes on start with software graphics, with
  or without a window. `-gpu host` works.
- The `topdrawer-test` device has a PIN, and until it is unlocked no
  newly installed app can start ("Activity class does not exist").
  `foolscap-test` is a copy of its settings with no lock.
