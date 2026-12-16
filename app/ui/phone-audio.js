// On a phone the page does not play anything itself: a service does
// (PlaybackService.kt), so that playing carries on with the app off the
// screen, the lock screen has controls, and headphone buttons work. This
// makes that service look like the page's own <audio> element, which is
// what the rest of the interface (app.js) is written against. Anywhere
// but the Android app this file does nothing.
(() => {
  const tauri = window.__TAURI__;
  // The screen tests stand something in for the service.
  const stood = window.foolscapPlayerAsk;
  if (!stood && (!tauri || !window.FoolscapDevice)) return;
  const ask = stood ?? ((command, args = {}) => tauri.core.invoke('player', { command, args }));
  // Between hearings from the service, where playing has got to is
  // worked out from the time gone by: for this long and no longer. Not
  // heard from in that time, the page was not being run, or the service
  // has gone, and the time gone by says nothing about what was played.
  const TRUST = 15000;
  const ms = (seconds) => Math.round(seconds * 1000);

  class PhoneAudio extends EventTarget {
    constructor() {
      super();
      this.about = {}; // key, title, artist, back and forward (seconds): said before play()
      this.file = null; // the file on this device, when there is one
      this.volume = 1; // fading is the service's business
      this.clear('');
    }

    clear(src) {
      this.address = src;
      this.currentSrc = src;
      this.file = null;
      this.loaded = false;
      this.at = 0; // where playing was when last heard from, seconds
      this.heard = 0; // and when that was
      this.moving = false;
      this.paused = true;
      this.ended = false;
      this.duration = NaN;
      this.readyState = 0;
      this.error = null;
      this.stretch = '';
    }

    emit(name) { this.dispatchEvent(new Event(name)); }

    get src() { return this.address; }
    set src(value) { this.clear(value); }

    get currentTime() {
      if (!this.moving) return this.at;
      const now = this.at + (Math.min(performance.now() - this.heard, TRUST) / 1000) * this.rate;
      return this.duration > 0 ? Math.min(now, this.duration) : now;
    }
    set currentTime(seconds) {
      if (Math.abs(seconds - this.currentTime) < 0.3) return;
      this.at = seconds;
      this.heard = performance.now();
      if (this.loaded) ask('seek', { position: ms(seconds) }).then((s) => this.take(s), () => {});
    }

    get playbackRate() { return this.rate ?? 1; }
    set playbackRate(rate) {
      this.at = this.currentTime;
      this.heard = performance.now();
      this.rate = rate;
      if (this.loaded) ask('speed', { speed: rate }).catch(() => {});
    }

    async play() {
      this.paused = false;
      this.ended = false;
      this.emit('play');
      let said;
      if (this.loaded) {
        said = await ask('play');
      } else {
        this.loaded = true;
        this.key = this.about.key ?? '';
        this.loading = (this.loading ?? 0) + 1;
        said = await ask('load', {
          url: this.file ?? this.address,
          key: this.key,
          title: this.about.title ?? '',
          artist: this.about.artist ?? '',
          position: ms(this.at),
          speed: this.playbackRate,
          a: ms(this.about.back ?? 10),
          b: ms(this.about.forward ?? 30),
        }).finally(() => { this.loading -= 1; });
      }
      this.take(said);
    }

    pause() {
      if (this.paused) return;
      this.at = this.currentTime;
      this.moving = false;
      this.paused = true;
      this.emit('pause');
      if (this.loaded) ask('pause').catch(() => {});
    }

    // A stretch to play over and over (seconds), or none. Done by the
    // service, which keeps time when the page is not being run.
    setStretch(from, to) {
      const stretch = from != null && to != null ? `${ms(from)}:${ms(to)}` : '';
      if (stretch === this.stretch || !this.loaded) return;
      this.stretch = stretch;
      ask('loop', stretch ? { a: ms(from), b: ms(to) } : { a: 0, b: -1 }).catch(() => {});
    }

    // What the service is to go on to when this ends: these, in order
    // (each as `load` takes it), or with `again` the same one once more.
    setAfter(items, again) {
      this.after = items.map((item) => item.key);
      ask('after', { list: JSON.stringify(items), again: Boolean(again) }).catch(() => {});
    }

    // Stop after this long (milliseconds), or with null not at all.
    setSleep(after) {
      ask('sleep', { a: after == null ? -1 : Math.max(0, Math.round(after)) }).catch(() => {});
    }

    // What the service says is so. It says whenever anything changes.
    take(said) {
      if (!said?.connected) return;
      // Something was chosen where the page was not: from a car's
      // screen, say. The page is told once, and takes it up.
      const live = said.key && said.stage !== 'idle' && said.stage !== 'ended';
      if (live && !this.loading && said.key !== this.key && !(this.loaded && this.after?.includes(said.key))) {
        if (this.elsewhere !== said.key) {
          this.elsewhere = said.key;
          this.dispatchEvent(new CustomEvent('elsewhere', { detail: { key: said.key } }));
        }
        return;
      }
      if (!this.loaded) return;
      // The player holds nothing, though the page gave it something: the
      // phone stopped it meanwhile (it does overnight) and it has been
      // started afresh. What was playing is given to it again when play
      // is next pressed, from where it had got to.
      if (!said.key && said.stage === 'idle' && !this.loading) {
        this.at = this.currentTime;
        this.loaded = false;
        this.moving = false;
        if (!this.paused) {
          this.paused = true;
          this.emit('pause');
        }
        return;
      }
      if ((said.key ?? '') !== this.key) {
        // The service has gone on down the line by itself.
        if (!said.key || !this.after?.includes(said.key)) return;
        const from = this.key;
        this.key = said.key;
        this.after = this.after.slice(this.after.indexOf(said.key) + 1);
        this.duration = NaN;
        this.readyState = 0;
        this.ended = false;
        this.error = null;
        this.stretch = '';
        this.currentSrc = said.key;
        this.paused = !said.wantsToPlay;
        this.dispatchEvent(new CustomEvent('moved', { detail: { from, to: said.key } }));
      }
      // Played through and begun again, where that was asked for.
      if (said.rounds > (this.rounds ?? said.rounds)) this.emit('again');
      this.rounds = said.rounds;
      if (said.error && !this.error) {
        this.error = { code: 0, message: said.error };
        this.moving = false;
        this.paused = true;
        this.emit('error');
        return;
      }
      if (said.duration > 0 && !(this.duration > 0)) {
        this.duration = said.duration / 1000;
        this.readyState = 1;
        this.emit('loadedmetadata');
      }
      const was = this.moving;
      this.at = said.position / 1000;
      this.heard = performance.now();
      this.moving = Boolean(said.playing);
      if (said.speed) this.rate = Math.round(said.speed * 100) / 100;
      if (said.stage === 'ended') {
        if (!this.ended) {
          this.ended = true;
          this.paused = true;
          this.moving = false;
          this.emit('pause');
          this.emit('ended');
        }
      } else if (said.stage !== 'idle') {
        // Paused or started from the lock screen, headphones, or by the sleep timer.
        if (!said.wantsToPlay && !this.paused) {
          this.paused = true;
          this.emit('pause');
        } else if (said.wantsToPlay && this.paused) {
          this.paused = false;
          this.ended = false;
          this.emit('play');
        }
      }
      if (this.moving && !was) this.emit('playing');
      this.emit('timeupdate');
    }

    // Ask the service where things are, now. Says whether it answered
    // for what the page believes is loaded: if not, and the page thinks
    // it is playing, where it has got to is only a guess.
    async sync() {
      const said = await ask('state').catch(() => null);
      this.take(said);
      if (!this.loaded) return false;
      return Boolean(said?.connected && (said.key ?? '') === this.key);
    }

    // The app has been opened while the service was already playing
    // something: take it up where it is. Gives the entry's key, or null.
    async adopt() {
      let said = null;
      for (let tries = 0; tries < 20 && !said; tries++) {
        said = await ask('state').catch(() => null);
        if (!said) await new Promise((r) => setTimeout(r, 150));
      }
      if (!said?.connected || !said.key || said.stage === 'idle' || said.stage === 'ended') return null;
      this.elsewhere = null;
      this.clear('playing already');
      this.loaded = true;
      this.key = said.key;
      this.paused = !said.wantsToPlay;
      this.take(said);
      return said.key;
    }

    // What was written down while the app may have been gone, once.
    async left() {
      let left = null;
      for (let tries = 0; tries < 20 && !left; tries++) {
        left = await ask('left').catch(() => null);
        if (!left) await new Promise((r) => setTimeout(r, 150));
      }
      return left?.key
        ? { key: left.key, seconds: left.position / 1000, ended: Boolean(left.ended), done: left.done ?? [], parted: left.parted ?? [] }
        : null;
    }

    // The page has recorded what happened itself; the service's note of it is not wanted.
    forgetLeft() { ask('left').catch(() => {}); }
  }

  const audio = new PhoneAudio();
  window.foolscapPlayer = (said) => audio.take(said);
  // The line moves between hearings, and drift is put right now and then.
  let ticks = 0;
  setInterval(() => {
    if (audio.paused || !audio.loaded) return;
    audio.emit('timeupdate');
    if (++ticks % 8 === 0) ask('state').then((s) => audio.take(s), () => {});
  }, 500);
  window.foolscapAudio = audio;
})();
