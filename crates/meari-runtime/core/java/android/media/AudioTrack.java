/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import dev.meari.android.Host;

/**
 * 앱이 만든 소리(점들)를 그대로 트는 길. 한 번 담아 두고 트는 방식(MODE_STATIC)과 계속
 * 이어 쓰는 방식(MODE_STREAM)이 있다. 이어 쓰는 방식의 write는 폰에서처럼, 아직 나가지
 * 않은 소리가 버퍼만큼 쌓여 있으면 자리가 날 때까지 기다린다.
 */
public class AudioTrack {
    public static final int MODE_STATIC = 0;
    public static final int MODE_STREAM = 1;
    public static final int STATE_UNINITIALIZED = 0;
    public static final int STATE_INITIALIZED = 1;
    public static final int STATE_NO_STATIC_DATA = 2;
    public static final int PLAYSTATE_STOPPED = 1;
    public static final int PLAYSTATE_PAUSED = 2;
    public static final int PLAYSTATE_PLAYING = 3;
    public static final int SUCCESS = 0;
    public static final int ERROR = -1;
    public static final int ERROR_BAD_VALUE = -2;
    public static final int ERROR_INVALID_OPERATION = -3;
    public static final int WRITE_BLOCKING = 0;
    public static final int WRITE_NON_BLOCKING = 1;

    private final int sampleRate;
    private final int channels;
    private final int encoding;
    private final int mode;
    /** 버퍼의 크기 (틀 수). */
    private final int bufferFrames;
    private int voice;
    private int playState = PLAYSTATE_STOPPED;
    /** 한 번 담아 두는 방식에서 지금까지 받은 점들. */
    private short[] fixed = new short[0];
    private int loops;

    public AudioTrack(int streamType, int sampleRateInHz, int channelConfig, int audioFormat,
            int bufferSizeInBytes, int mode) {
        this(streamType, sampleRateInHz, channelConfig, audioFormat, bufferSizeInBytes, mode, 0);
    }

    public AudioTrack(int streamType, int sampleRateInHz, int channelConfig, int audioFormat,
            int bufferSizeInBytes, int mode, int sessionId) {
        if (sampleRateInHz < 4000 || sampleRateInHz > 192000) {
            throw new IllegalArgumentException(sampleRateInHz + "Hz is not a supported sample rate.");
        }
        if (audioFormat == AudioFormat.ENCODING_DEFAULT) {
            audioFormat = AudioFormat.ENCODING_PCM_16BIT;
        }
        if (audioFormat != AudioFormat.ENCODING_PCM_16BIT
                && audioFormat != AudioFormat.ENCODING_PCM_8BIT
                && audioFormat != AudioFormat.ENCODING_PCM_FLOAT) {
            throw new IllegalArgumentException("Unsupported sample encoding.");
        }
        if (mode != MODE_STATIC && mode != MODE_STREAM) {
            throw new IllegalArgumentException("Invalid mode.");
        }
        this.sampleRate = sampleRateInHz;
        this.channels = AudioFormat.channels(channelConfig);
        this.encoding = audioFormat;
        this.mode = mode;
        int frameBytes = channels * bytesPerSample(audioFormat);
        this.bufferFrames = Math.max(bufferSizeInBytes / frameBytes, sampleRateInHz / 20);
        this.voice = Host.audioNew(sampleRateInHz, channels, mode == MODE_STREAM);
    }

    public AudioTrack(AudioAttributes attributes, AudioFormat format, int bufferSizeInBytes,
            int mode, int sessionId) {
        this(AudioManager.STREAM_MUSIC, format.getSampleRate(), format.getChannelMask(),
                format.getEncoding(), bufferSizeInBytes, mode, sessionId);
    }

    private static int bytesPerSample(int encoding) {
        return encoding == AudioFormat.ENCODING_PCM_8BIT ? 1
                : encoding == AudioFormat.ENCODING_PCM_FLOAT ? 4 : 2;
    }

    /** 끊기지 않고 틀 수 있는 가장 작은 버퍼 (바이트). 0.1초 분량으로 답한다. */
    public static int getMinBufferSize(int sampleRateInHz, int channelConfig, int audioFormat) {
        if (sampleRateInHz < 4000 || sampleRateInHz > 192000) {
            return ERROR_BAD_VALUE;
        }
        return sampleRateInHz / 10 * AudioFormat.channels(channelConfig)
                * bytesPerSample(audioFormat);
    }

    public static float getMinVolume() {
        return 0f;
    }

    public static float getMaxVolume() {
        return 1f;
    }

    public static int getNativeOutputSampleRate(int streamType) {
        return 44100;
    }

    public int getState() {
        if (voice == 0) {
            return STATE_UNINITIALIZED;
        }
        return mode == MODE_STATIC && fixed.length == 0 ? STATE_NO_STATIC_DATA : STATE_INITIALIZED;
    }

    public int getPlayState() {
        return playState;
    }

    public int getSampleRate() {
        return sampleRate;
    }

    public int getPlaybackRate() {
        return sampleRate;
    }

    public int getChannelCount() {
        return channels;
    }

    public int getAudioFormat() {
        return encoding;
    }

    public int getStreamType() {
        return AudioManager.STREAM_MUSIC;
    }

    public int getAudioSessionId() {
        return voice;
    }

    public int getBufferSizeInFrames() {
        return bufferFrames;
    }

    public int getPlaybackHeadPosition() {
        return voice == 0 ? 0 : Host.audioInfo(voice, 2);
    }

    public void play() {
        if (voice == 0) {
            throw new IllegalStateException("play() called on uninitialized AudioTrack.");
        }
        playState = PLAYSTATE_PLAYING;
        Host.audioPlay(voice);
    }

    public void pause() {
        if (voice == 0) {
            throw new IllegalStateException("pause() called on uninitialized AudioTrack.");
        }
        playState = PLAYSTATE_PAUSED;
        Host.audioStop(voice, false);
    }

    public void stop() {
        if (voice == 0) {
            throw new IllegalStateException("stop() called on uninitialized AudioTrack.");
        }
        playState = PLAYSTATE_STOPPED;
        // 이어 쓰는 방식에서 남은 소리는 폰에서는 끝까지 나간다. 여기서는 바로 끊는다.
        Host.audioStop(voice, true);
    }

    public void flush() {
        if (voice != 0 && mode == MODE_STREAM && playState != PLAYSTATE_PLAYING) {
            Host.audioStop(voice, true);
        }
    }

    public void release() {
        if (voice != 0) {
            Host.audioRelease(voice);
            voice = 0;
        }
        playState = PLAYSTATE_STOPPED;
    }

    public int reloadStaticData() {
        if (mode != MODE_STATIC || voice == 0) {
            return ERROR_INVALID_OPERATION;
        }
        Host.audioSeek(voice, 0);
        return SUCCESS;
    }

    public int setPlaybackHeadPosition(int positionInFrames) {
        if (mode != MODE_STATIC || voice == 0 || playState == PLAYSTATE_PLAYING) {
            return ERROR_INVALID_OPERATION;
        }
        Host.audioSeek(voice, positionInFrames);
        return SUCCESS;
    }

    /** 되풀이: 담아 둔 소리 전체를 되풀이하는 것만 된다 (구간은 보지 않는다). */
    public int setLoopPoints(int startInFrames, int endInFrames, int loopCount) {
        if (mode != MODE_STATIC || voice == 0) {
            return ERROR_INVALID_OPERATION;
        }
        if (startInFrames != 0 || (endInFrames != 0 && endInFrames * channels != fixed.length)) {
            Host.notice("AudioTrack.setLoopPoints (소리의 한 구간만 되풀이하는 것은 없음)");
        }
        loops = loopCount;
        Host.audioLoops(voice, loopCount);
        return SUCCESS;
    }

    public int setStereoVolume(float leftGain, float rightGain) {
        if (voice == 0) {
            return ERROR_INVALID_OPERATION;
        }
        Host.audioVolume(voice, leftGain, rightGain);
        return SUCCESS;
    }

    public int setVolume(float gain) {
        return setStereoVolume(gain, gain);
    }

    public int setPlaybackRate(int sampleRateInHz) {
        if (voice == 0 || sampleRateInHz <= 0) {
            return ERROR_BAD_VALUE;
        }
        Host.audioSpeed(voice, sampleRateInHz / (float) sampleRate);
        return SUCCESS;
    }

    public int write(short[] audioData, int offsetInShorts, int sizeInShorts) {
        if (voice == 0) {
            return ERROR_INVALID_OPERATION;
        }
        if (audioData == null || offsetInShorts < 0 || sizeInShorts < 0
                || offsetInShorts + sizeInShorts > audioData.length) {
            return ERROR_BAD_VALUE;
        }
        if (mode == MODE_STATIC) {
            short[] grown = new short[fixed.length + sizeInShorts];
            System.arraycopy(fixed, 0, grown, 0, fixed.length);
            System.arraycopy(audioData, offsetInShorts, grown, fixed.length, sizeInShorts);
            fixed = grown;
            Host.audioWrite(voice, fixed, 0, fixed.length);
            Host.audioLoops(voice, loops);
            return sizeInShorts;
        }
        // 버퍼에 자리가 나는 만큼씩 나눠 쓴다.
        int written = 0;
        while (written < sizeInShorts) {
            int room = (bufferFrames - Host.audioPending(voice)) * channels;
            if (room <= 0) {
                if (playState != PLAYSTATE_PLAYING || !waitForRoom()) {
                    break;
                }
                continue;
            }
            int count = Math.min(room, sizeInShorts - written);
            Host.audioWrite(voice, audioData, offsetInShorts + written, count);
            written += count;
        }
        return written;
    }

    /** 소리가 나가서 자리가 날 때까지 잠깐 쉰다. 깨워졌으면(interrupt) false. */
    private boolean waitForRoom() {
        try {
            Thread.sleep(5);
            return voice != 0;
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
            return false;
        }
    }

    public int write(byte[] audioData, int offsetInBytes, int sizeInBytes) {
        if (voice == 0) {
            return ERROR_INVALID_OPERATION;
        }
        if (audioData == null || offsetInBytes < 0 || sizeInBytes < 0
                || offsetInBytes + sizeInBytes > audioData.length) {
            return ERROR_BAD_VALUE;
        }
        boolean eightBit = encoding == AudioFormat.ENCODING_PCM_8BIT;
        int count = eightBit ? sizeInBytes : sizeInBytes / 2;
        short[] samples = new short[count];
        for (int i = 0; i < count; i++) {
            if (eightBit) {
                samples[i] = (short) (((audioData[offsetInBytes + i] & 0xff) - 128) << 8);
            } else {
                samples[i] = (short) ((audioData[offsetInBytes + 2 * i] & 0xff)
                        | (audioData[offsetInBytes + 2 * i + 1] << 8));
            }
        }
        int written = write(samples, 0, count);
        return written < 0 ? written : eightBit ? written : written * 2;
    }

    public int write(float[] audioData, int offsetInFloats, int sizeInFloats, int writeMode) {
        if (audioData == null || offsetInFloats < 0 || sizeInFloats < 0
                || offsetInFloats + sizeInFloats > audioData.length) {
            return ERROR_BAD_VALUE;
        }
        short[] samples = new short[sizeInFloats];
        for (int i = 0; i < sizeInFloats; i++) {
            float value = Math.max(-1f, Math.min(1f, audioData[offsetInFloats + i]));
            samples[i] = (short) (value * 32767);
        }
        return write(samples, 0, sizeInFloats);
    }

    public static class Builder {
        private AudioFormat format = new AudioFormat();
        private int bufferSize;
        private int mode = MODE_STREAM;

        public Builder setAudioAttributes(AudioAttributes attributes) {
            return this;
        }

        public Builder setAudioFormat(AudioFormat format) {
            this.format = format;
            return this;
        }

        public Builder setBufferSizeInBytes(int bufferSizeInBytes) {
            this.bufferSize = bufferSizeInBytes;
            return this;
        }

        public Builder setTransferMode(int mode) {
            this.mode = mode;
            return this;
        }

        public Builder setSessionId(int sessionId) {
            return this;
        }

        public AudioTrack build() {
            return new AudioTrack(null, format, bufferSize, mode, 0);
        }
    }
}
