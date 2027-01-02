/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import dev.meari.android.Host;

/**
 * 소리의 크기. 메아리에는 소리 종류별 크기가 따로 없다: 어느 종류를 바꿔도 이 앱의 소리
 * 전체가 커지고 작아진다 (윈도우의 소리 크기는 건드리지 않는다).
 */
public class AudioManager {
    public static final String PROPERTY_OUTPUT_SAMPLE_RATE = "android.media.property.OUTPUT_SAMPLE_RATE";
    public static final String PROPERTY_OUTPUT_FRAMES_PER_BUFFER =
            "android.media.property.OUTPUT_FRAMES_PER_BUFFER";

    /** 소리 장치의 성질. 메아리의 믹서는 44100Hz이고, 나머지는 모른다(null). */
    public String getProperty(String key) {
        if (PROPERTY_OUTPUT_SAMPLE_RATE.equals(key)) {
            return "44100";
        }
        return null;
    }

    public static final int STREAM_VOICE_CALL = 0;
    public static final int STREAM_SYSTEM = 1;
    public static final int STREAM_RING = 2;
    public static final int STREAM_MUSIC = 3;
    public static final int STREAM_ALARM = 4;
    public static final int STREAM_NOTIFICATION = 5;
    public static final int STREAM_DTMF = 8;
    public static final int USE_DEFAULT_STREAM_TYPE = Integer.MIN_VALUE;
    public static final int RINGER_MODE_SILENT = 0;
    public static final int RINGER_MODE_VIBRATE = 1;
    public static final int RINGER_MODE_NORMAL = 2;
    public static final int ADJUST_LOWER = -1;
    public static final int ADJUST_SAME = 0;
    public static final int ADJUST_RAISE = 1;
    public static final int FLAG_SHOW_UI = 1;
    public static final int FLAG_PLAY_SOUND = 4;
    public static final int AUDIOFOCUS_GAIN = 1;
    public static final int AUDIOFOCUS_GAIN_TRANSIENT = 2;
    public static final int AUDIOFOCUS_GAIN_TRANSIENT_MAY_DUCK = 3;
    public static final int AUDIOFOCUS_LOSS = -1;
    public static final int AUDIOFOCUS_LOSS_TRANSIENT = -2;
    public static final int AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK = -3;
    public static final int AUDIOFOCUS_REQUEST_FAILED = 0;
    public static final int AUDIOFOCUS_REQUEST_GRANTED = 1;
    public static final int AUDIO_SESSION_ID_GENERATE = 0;
    public static final int FX_KEY_CLICK = 0;

    private static final int STEPS = 15;

    public interface OnAudioFocusChangeListener {
        void onAudioFocusChange(int focusChange);
    }

    public int getStreamMaxVolume(int streamType) {
        return STEPS;
    }

    public int getStreamVolume(int streamType) {
        return Math.round(Host.audioMaster() * STEPS);
    }

    public void setStreamVolume(int streamType, int index, int flags) {
        Host.setAudioMaster(Math.max(0, Math.min(STEPS, index)) / (float) STEPS);
    }

    public void adjustStreamVolume(int streamType, int direction, int flags) {
        setStreamVolume(streamType, getStreamVolume(streamType) + direction, flags);
    }

    public void adjustVolume(int direction, int flags) {
        adjustStreamVolume(STREAM_MUSIC, direction, flags);
    }

    public int getRingerMode() {
        return RINGER_MODE_NORMAL;
    }

    public boolean isMusicActive() {
        return false;
    }

    public boolean isSpeakerphoneOn() {
        return true;
    }

    public boolean isWiredHeadsetOn() {
        return false;
    }

    /** 다른 앱과 소리를 다투지 않는다: 언제나 쓸 수 있다. */
    public int requestAudioFocus(OnAudioFocusChangeListener listener, int streamType,
            int durationHint) {
        return AUDIOFOCUS_REQUEST_GRANTED;
    }

    public int abandonAudioFocus(OnAudioFocusChangeListener listener) {
        return AUDIOFOCUS_REQUEST_GRANTED;
    }

    /** 누를 때 나는 소리는 없다. */
    public void playSoundEffect(int effectType) {
    }

    public void playSoundEffect(int effectType, float volume) {
    }

    public int generateAudioSessionId() {
        return 1;
    }
}
