// Passive taps on the actual gain outputs. Playback stays on the browser's clock.
import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';

export async function observeAudio(page, log) {
  await page.addInitScript(() => {
    const sources = [];
    const states = [];
    const effects = [];
    const names = ['Jump', 'Die', 'Missile', 'Slam', 'Spring', 'Nug', 'Star',
      'Heal', 'Treasure', 'Hurt', 'Unlock', 'Swap', 'Buddy',
      'Paint', 'Ribbon', 'Strike', 'DieReady', 'MissileReady'];
    const outputs = new WeakMap();
    const connect = AudioNode.prototype.connect;
    AudioNode.prototype.connect = function (output, ...rest) {
      const result = connect.call(this, output, ...rest);
      outputs.set(this, output);
      return result;
    };

    // Attach only to the particular source's gain, and only if it actually
    // reaches the speakers. A neighbouring voice cannot pass this check.
    function tap(source, size) {
      const bus = outputs.get(source);
      const mix = outputs.get(bus);
      if (!(bus instanceof GainNode) || !(mix instanceof WaveShaperNode)
          || outputs.get(mix) !== source.context.destination) return;
      const analyser = source.context.createAnalyser();
      analyser.fftSize = size;
      connect.call(bus, analyser);
      return analyser;
    }
    const samples = new Float32Array(32768);
    function rms(meter) {
      if (!meter) return 0;
      meter.getFloatTimeDomainData(samples);
      let energy = 0;
      for (let i = 0; i < meter.fftSize; i++) energy += samples[i] * samples[i];
      return Math.sqrt(energy / meter.fftSize);
    }

    let meter;
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (...args) {
      const analyser = tap(this, this.loop ? 4096 : 32768);
      const result = start.apply(this, args);
      const startedAt = this.context.currentTime;
      if (!this.loop) {
        const id = this.cueId;
        const shot = { id, cue: names[id], startedAt, duration: this.buffer.duration,
          ended: false, rms: 0 };
        effects.push(shot);
        // Keep evidence of short clips even if a screenshot delays polling.
        const measure = () => { shot.rms = Math.max(shot.rms, rms(analyser)); };
        const timer = setInterval(measure, 50);
        this.addEventListener('ended', () => {
          clearInterval(timer);
          measure();
          shot.ended = true;
        }, { once: true });
        return result;
      }
      this.startedAt = startedAt;
      meter ??= analyser;
      sources.push(this);
      const record = () => states.push(this.context.state);
      record();
      this.context.addEventListener('statechange', record);
      return result;
    };
    window.readEffects = () => effects;
    window.readMusic = () => {
      const source = sources[0];
      if (!source || !meter) return { starts: sources.length };
      return { starts: sources.length, loop: source.loop, duration: source.buffer.duration,
        states, state: source.context.state, time: source.context.currentTime - source.startedAt,
        rms: rms(meter) };
    };
  });
  const readEffects = () => page.evaluate(() => window.readEffects());
  const readMusic = () => page.evaluate(() => window.readMusic());
  async function sound(mode) {
    const end = Date.now() + 10_000;
    let result;
    do {
      result = await readMusic();
      const { starts, loop, duration, state, rms, time } = result;
      assert(starts <= 1, 'Duplicate music source');
      if (starts && loop && duration > 0) {
        if (mode === 'playing' && state === 'running' && rms > .0001) break;
        if (mode === 'paused' && state === 'suspended') {
          await delay(125);
          assert.equal((await readMusic()).time, time, 'Paused music clock advanced');
          break;
        }
        if (mode === 'muted' && state === 'running' && rms < .000001) {
          await delay(160);
          const next = await readMusic();
          if (next.time > time && next.rms < .000001) break;
        }
      }
      await delay(50);
    } while (Date.now() < end);
    log('Music ' + mode + ' ' + JSON.stringify(result));
    assert(Date.now() < end, 'Missing music state ' + mode);
  }
  return { readMusic, readEffects, sound };
}
