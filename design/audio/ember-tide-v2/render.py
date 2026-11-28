#!/usr/bin/env python3
"""Render an original, sample-free chiptune loop using the Python standard library."""
from array import array
from pathlib import Path
import hashlib
import json
import math
import random
import struct
import wave

ROOT = Path(__file__).resolve().parent
SR = 48000
BPM = 84
BEAT = 60 / BPM
BARS = 16
N = round(BARS * 4 * BEAT * SR)
TAU = 2 * math.pi
rng = random.Random(83018)
left, right = array('f', [0]) * N, array('f', [0]) * N
TABLE_SIZE = 4096

def table(kind):
    result = []
    for i in range(TABLE_SIZE):
        phase = TAU * i / TABLE_SIZE
        if kind == 'pulse':
            v = sum(math.sin(phase * h) / h for h in range(1, 16, 2))
        elif kind == 'pluck':
            v = sum(math.cos(phase * h) * math.sin(math.pi * h * .27) / h for h in range(1, 13))
        elif kind == 'triangle':
            v = sum((-1) ** ((h - 1) // 2) * math.sin(phase * h) / (h*h) for h in range(1, 12, 2))
        else:
            v = math.sin(phase) + .15 * math.sin(2 * phase)
        result.append(v)
    scale = max(abs(v) for v in result)
    return [v / scale for v in result]

TABLES = {k: table(k) for k in ['pulse', 'pluck', 'triangle', 'pad']}
score = []

def note(beat, midi, length, volume, kind='pulse', pan=0.):
    score.append(dict(beat=beat, midi=midi, length=length, voice=kind, gain=volume, pan=pan))
    hz = 440 * 2 ** ((midi - 69) / 12)
    size = round(length * BEAT * SR)
    start = round(beat * BEAT * SR)
    attack = min(size // 4, round(SR * (.10 if kind == 'pad' else .012)))
    release = min(size // 3, round(SR * (.18 if kind == 'pad' else .07)))
    lp = math.sqrt((1-pan)/2) * volume
    rp = math.sqrt((1+pan)/2) * volume
    wavetable = TABLES[kind]
    phase = 0.
    step = hz * TABLE_SIZE / SR
    for i in range(size):
        env = min(1., i / max(1, attack), (size - 1 - i) / max(1, release))
        env *= (.12 + .88 * math.exp(-i / (SR * .33))) if kind == 'pluck' else 1.
        if kind == 'pulse':
            env *= .76 + .24 * math.exp(-i / (SR * .16))
            phase += step * (1 + .0018 * math.sin(TAU * 4.3 * i / SR))
        else:
            phase += step
        pos = phase % TABLE_SIZE
        j = int(pos)
        value = (wavetable[j] + (wavetable[(j+1) % TABLE_SIZE] - wavetable[j]) * (pos-j)) * env
        index = (start + i) % N
        left[index] += value * lp
        right[index] += value * rp

# Original melody and chord progression; only broad rhythmic/tonal traits
# were informed by aggregate measurements of the supplied 0:00-0:35 excerpt.
phrases = [
 [(.5,67,.65),(1.5,71,.4),(2.25,69,.4),(3.,64,.8)],
 [(.25,67,.45),(1.,66,.4),(1.75,64,.85),(3.25,62,.4)],
 [(.5,64,.45),(1.25,67,.4),(2.,71,.65),(3.,69,.65)],
 [(.25,66,.7),(1.5,63,.4),(2.25,66,.4),(3.25,69,.4)],
 [(.25,71,.7),(1.25,74,.45),(2.,71,.4),(2.75,67,.85)],
 [(.5,69,.7),(1.75,67,.4),(2.5,64,1.)],
 [(0.,66,.55),(1.,69,.4),(1.75,67,.55),(2.75,64,.85)],
 [(.25,63,.5),(1.,66,.4),(1.75,69,.65),(3.,66,.75)],
]
chords = [
 (40,[59,64,67,66]), (36,[59,64,67,62]),
 (45,[60,64,67,71]), (35,[57,63,66,69]),
 (40,[59,64,67,71]), (43,[59,62,66,69]),
 (45,[60,64,67,71]), (35,[57,63,66,69]),
]
for bar in range(BARS):
    root, chord = chords[bar % 8]
    base = bar * 4
    for j, pitch in enumerate(chord):
        note(base, pitch, 3.96, .014, 'pad', [-.65,.35,-.25,.65][j])
    for offset, interval, duration in [(0,0,.6),(.75,7,.32),(1.5,12,.4),(2.25,0,.55),(3.5,7,.32)]:
        note(base+offset, root+interval, duration, .17, 'triangle', 0.)
    # Syncopated chip plucks keep the pace relaxed rather than a constant arpeggio.
    for j, offset in enumerate([.25,.75,1.25,1.75,2.5,2.75,3.25,3.75]):
        note(base+offset, chord[(j+bar)%4], .24, .038, 'pluck', -.4 if j%2 else .4)
    melody = list(phrases[bar % 8])
    if bar in (9,13):
        melody[-1] = (3.25,66 if bar==9 else 71,.5)
    for onset,pitch,duration in melody:
        note(base+onset,pitch,duration,.22,'pluck',-.08)
    if bar in (11,15):
        note(base+3.5,71 if bar==11 else 66,.22,.045,'pluck',.3)

# Synthesized drums: swept sine kick, short filtered noise snare and soft hats.
def drum(kind):
    seconds = {'kick':.24,'snare':.16,'hat':.055,'rim':.045}[kind]
    samples=[];phase=0.;previous=0.
    for i in range(round(SR*seconds)):
        t=i/SR
        noise=rng.uniform(-1,1)
        if kind=='kick':
            phase += TAU*(47+90*math.exp(-t*30))/SR
            v=math.sin(phase)*math.exp(-t*18)*min(1,t/.003)
        elif kind=='snare':
            v=(.6*(noise-previous)+.35*math.sin(TAU*175*t))*math.exp(-t*30)*min(1,t/.002)
        elif kind=='rim':
            v=(math.sin(TAU*860*t)+.4*math.sin(TAU*1370*t))*math.exp(-t*100)*min(1,t/.001)
        else:
            v=(noise-previous)*math.exp(-t*80)*min(1,t/.001)
        previous=noise
        v*=min(1.,(seconds-t)/.005)
        samples.append(v)
    return samples
DRUMS={k:drum(k) for k in ['kick','snare','hat','rim']}
def hit(beat,kind,gain,pan=0):
    start=round(beat*BEAT*SR)
    for i,v in enumerate(DRUMS[kind]):
        index=(start+i)%N
        left[index]+=v*gain*math.sqrt((1-pan)/2)
        right[index]+=v*gain*math.sqrt((1+pan)/2)
for bar in range(BARS):
    b=bar*4
    for offset,gain in [(0,.21),(1.5,.10),(2.75,.14)]:hit(b+offset,'kick',gain)
    for offset in [1,3]:hit(b+offset,'snare',.045,.12)
    for j in range(16):hit(b+j*.25+(.012 if j%2 else 0),'hat',.014 if j%4==2 else .006,.35)
    if bar%2:hit(b+3.75,'rim',.025,-.4)

# Circular delay wraps every tail into the beginning. No intro, outro or fade.
dry_l,dry_r=array('f',left),array('f',right)
for delay,gain in [(BEAT*.75,.15),(BEAT*1.5,.065),(BEAT*2.25,.025)]:
    shift=round(delay*SR)
    for i in range(N):
        left[i]+=dry_r[(i-shift)%N]*gain
        right[i]+=dry_l[(i-shift)%N]*gain
mean_l=sum(left)/N;mean_r=sum(right)/N
for i in range(N):
    left[i]=math.tanh((left[i]-mean_l)*1.12)
    right[i]=math.tanh((right[i]-mean_r)*1.12)
peak=max(max(abs(x) for x in left),max(abs(x) for x in right))
gain=10**(-2/20)/peak
pcm=array('h')
for l,r in zip(left,right):pcm.extend((round(l*gain*32767),round(r*gain*32767)))
path=ROOT/'ember-tide-loop.wav'
with wave.open(str(path),'wb') as w:
    w.setnchannels(2);w.setsampwidth(2);w.setframerate(SR);w.writeframes(pcm.tobytes())
# RIFF sampler metadata: one forward loop covering every sample, play count 0=infinite.
smpl=struct.pack('<9I',0,0,round(1e9/SR),60,0,0,0,1,0)+struct.pack('<6I',0,0,0,N-1,0,0)
with path.open('r+b') as f:
    f.seek(0,2);f.write(b'smpl'+struct.pack('<I',len(smpl))+smpl)
    size=f.tell();f.seek(4);f.write(struct.pack('<I',size-8))
# A short audition crosses the exact end/start boundary, without crossfading it.
edge=4*SR*2
with wave.open(str(ROOT/'loop-seam-preview.wav'),'wb') as w:
    w.setnchannels(2);w.setsampwidth(2);w.setframerate(SR)
    w.writeframes(pcm[-edge:].tobytes()+pcm[:edge].tobytes())
report={
 'title':'Ember Tide — reference-informed revision','bpm':BPM,'bars':BARS,'duration_seconds':N/SR,
 'sample_rate':SR,'channels':2,'loop_start_frame':0,'loop_end_frame_exclusive':N,
 'peak_dbfs':20*math.log10(max(abs(x) for x in pcm)/32768),
 'boundary_step_dbfs':20*math.log10(max(1,abs(pcm[0]-pcm[-2]),abs(pcm[1]-pcm[-1]))/32768),
 'sha256':hashlib.sha256(path.read_bytes()).hexdigest(),
 'composition':'Original melody, harmony, arrangement and synthesized instruments. No reference audio or samples used.',
}
(ROOT/'score.json').write_text(json.dumps({'metadata':report,'notes':score},indent=2)+'\n')
(ROOT/'validation.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps(report,indent=2))
