/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

/** 소리의 쓰임새. 메아리에서는 어떤 쓰임새든 똑같이 난다. */
public final class AudioAttributes {
    public static final int CONTENT_TYPE_UNKNOWN = 0;
    public static final int CONTENT_TYPE_SPEECH = 1;
    public static final int CONTENT_TYPE_MUSIC = 2;
    public static final int CONTENT_TYPE_MOVIE = 3;
    public static final int CONTENT_TYPE_SONIFICATION = 4;
    public static final int USAGE_UNKNOWN = 0;
    public static final int USAGE_MEDIA = 1;
    public static final int USAGE_ALARM = 4;
    public static final int USAGE_NOTIFICATION = 5;
    public static final int USAGE_NOTIFICATION_RINGTONE = 6;
    public static final int USAGE_ASSISTANCE_SONIFICATION = 13;
    public static final int USAGE_GAME = 14;

    private int usage;
    private int contentType;

    AudioAttributes() {
    }

    public int getUsage() {
        return usage;
    }

    public int getContentType() {
        return contentType;
    }

    public static class Builder {
        private final AudioAttributes attributes = new AudioAttributes();

        public Builder setUsage(int usage) {
            attributes.usage = usage;
            return this;
        }

        public Builder setContentType(int contentType) {
            attributes.contentType = contentType;
            return this;
        }

        public Builder setLegacyStreamType(int streamType) {
            return this;
        }

        public Builder setFlags(int flags) {
            return this;
        }

        public AudioAttributes build() {
            return attributes;
        }
    }
}
