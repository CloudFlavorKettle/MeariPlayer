/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

/** 소리의 모양: 점의 크기, 채널, 빠르기. */
public final class AudioFormat {
    public static final int ENCODING_INVALID = 0;
    public static final int ENCODING_DEFAULT = 1;
    public static final int ENCODING_PCM_16BIT = 2;
    public static final int ENCODING_PCM_8BIT = 3;
    public static final int ENCODING_PCM_FLOAT = 4;
    public static final int CHANNEL_INVALID = 0;
    public static final int CHANNEL_OUT_DEFAULT = 1;
    public static final int CHANNEL_CONFIGURATION_DEFAULT = 1;
    public static final int CHANNEL_CONFIGURATION_MONO = 2;
    public static final int CHANNEL_CONFIGURATION_STEREO = 3;
    public static final int CHANNEL_OUT_FRONT_LEFT = 4;
    public static final int CHANNEL_OUT_FRONT_RIGHT = 8;
    public static final int CHANNEL_OUT_MONO = 4;
    public static final int CHANNEL_OUT_STEREO = 12;

    private int encoding = ENCODING_PCM_16BIT;
    private int sampleRate = 44100;
    private int channelMask = CHANNEL_OUT_STEREO;

    AudioFormat() {
    }

    public int getEncoding() {
        return encoding;
    }

    public int getSampleRate() {
        return sampleRate;
    }

    public int getChannelMask() {
        return channelMask;
    }

    public int getChannelCount() {
        return channels(channelMask);
    }

    /** 채널 설정 값이 뜻하는 채널 수 (하나 아니면 둘). */
    static int channels(int channelConfig) {
        return channelConfig == CHANNEL_OUT_STEREO || channelConfig == CHANNEL_CONFIGURATION_STEREO
                ? 2 : 1;
    }

    public static class Builder {
        private final AudioFormat format = new AudioFormat();

        public Builder setEncoding(int encoding) {
            format.encoding = encoding;
            return this;
        }

        public Builder setSampleRate(int sampleRate) {
            format.sampleRate = sampleRate;
            return this;
        }

        public Builder setChannelMask(int channelMask) {
            format.channelMask = channelMask;
            return this;
        }

        public AudioFormat build() {
            return format;
        }
    }
}
