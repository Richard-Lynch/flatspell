// A passive tap on the real soundtrack gain. Playback stays on the browser's clock.
import assert from 'node:assert/strict';
import { setTimeout as delay } from 'node:timers/promises';

export async function observeAudio(page, log) {
  await page.addInitScript(() => {
    const sources = [];
    const states = [];
    let meter;
    const start = AudioBufferSourceNode.prototype.start;
    AudioBufferSourceNode.prototype.start = function (...args) {
      const result = start.apply(this, args);
      if (!this.loop) return result;
      this.startedAt = this.context.currentTime;
      sources.push(this);
      const record = () => states.push(this.context.state);
      record();
      this.context.addEventListener('statechange', record);
      return result;
    };
    const connect = AudioNode.prototype.connect;
    AudioNode.prototype.connect = function (output, ...rest) {
      const result = connect.call(this, output, ...rest);
      if (output === this.context.destination && !meter) {
        meter = this.context.createAnalyser();
        meter.fftSize = 4096;
        connect.call(this, meter);
      }
      return result;
    };
    window.readMusic = () => {
      const source = sources[0];
      if (!source || !meter) return { starts: sources.length };
      const samples = new Float32Array(meter.fftSize);
      meter.getFloatTimeDomainData(samples);
      const energy = samples.reduce((sum, value) => sum + value * value, 0);
      return { starts: sources.length, loop: source.loop, duration: source.buffer.duration,
        states, state: source.context.state, time: source.context.currentTime - source.startedAt,
        rms: Math.sqrt(energy / samples.length) };
    };
  });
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
  return { readMusic, sound };
}
