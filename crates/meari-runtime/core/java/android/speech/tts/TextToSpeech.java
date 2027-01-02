/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.speech.tts;

import android.content.Context;
import android.os.Handler;
import dev.meari.android.Host;
import java.util.HashMap;
import java.util.Locale;

/**
 * 글을 소리 내어 읽기. 메아리에는 아직 없다: 폰에 읽어 주는 부품이 없을 때처럼 "준비하지
 * 못했다"(ERROR)고 알려 주고, 읽으라는 말에는 실패했다고 답한다.
 */
public class TextToSpeech {
    public static final int SUCCESS = 0;
    public static final int ERROR = -1;
    public static final int STOPPED = -2;
    public static final int QUEUE_FLUSH = 0;
    public static final int QUEUE_ADD = 1;
    public static final int LANG_AVAILABLE = 0;
    public static final int LANG_MISSING_DATA = -1;
    public static final int LANG_NOT_SUPPORTED = -2;

    public interface OnInitListener {
        void onInit(int status);
    }

    public class Engine {
        public static final String KEY_PARAM_STREAM = "streamType";
        public static final String KEY_PARAM_UTTERANCE_ID = "utteranceId";
        public static final String KEY_PARAM_VOLUME = "volume";
    }

    public TextToSpeech(Context context, final OnInitListener listener) {
        Host.notice("TextToSpeech (글을 소리 내어 읽는 기능은 아직 없음)");
        if (listener != null) {
            new Handler(android.os.Looper.getMainLooper()).post(new Runnable() {
                public void run() {
                    listener.onInit(ERROR);
                }
            });
        }
    }

    public TextToSpeech(Context context, OnInitListener listener, String engine) {
        this(context, listener);
    }

    public int speak(String text, int queueMode, HashMap<String, String> params) {
        return ERROR;
    }

    public int speak(CharSequence text, int queueMode, android.os.Bundle params,
            String utteranceId) {
        return ERROR;
    }

    public int playSilence(long durationInMs, int queueMode, HashMap<String, String> params) {
        return ERROR;
    }

    public boolean isSpeaking() {
        return false;
    }

    public int stop() {
        return ERROR;
    }

    public void shutdown() {
    }

    public int setOnUtteranceProgressListener(UtteranceProgressListener listener) {
        return ERROR;
    }

    public int setAudioAttributes(android.media.AudioAttributes audioAttributes) {
        return ERROR;
    }

    public int setLanguage(Locale loc) {
        return LANG_NOT_SUPPORTED;
    }

    public int isLanguageAvailable(Locale loc) {
        return LANG_NOT_SUPPORTED;
    }

    public int setSpeechRate(float speechRate) {
        return ERROR;
    }

    public int setPitch(float pitch) {
        return ERROR;
    }
}
