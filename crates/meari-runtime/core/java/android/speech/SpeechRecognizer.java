/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.speech;

import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;

/** 말을 글로 받아 적는 것. 메아리에는 없다: 쓸 수 없다고 답하고, 들으라고 하면 오류를 알린다. */
public class SpeechRecognizer {
    public static final String RESULTS_RECOGNITION = "results_recognition";
    public static final String CONFIDENCE_SCORES = "confidence_scores";
    public static final int ERROR_NETWORK_TIMEOUT = 1;
    public static final int ERROR_NETWORK = 2;
    public static final int ERROR_AUDIO = 3;
    public static final int ERROR_SERVER = 4;
    public static final int ERROR_CLIENT = 5;
    public static final int ERROR_SPEECH_TIMEOUT = 6;
    public static final int ERROR_NO_MATCH = 7;
    public static final int ERROR_RECOGNIZER_BUSY = 8;
    public static final int ERROR_INSUFFICIENT_PERMISSIONS = 9;

    private RecognitionListener listener;

    private SpeechRecognizer() {
    }

    public static boolean isRecognitionAvailable(Context context) {
        return false;
    }

    public static SpeechRecognizer createSpeechRecognizer(Context context) {
        return new SpeechRecognizer();
    }

    public static SpeechRecognizer createSpeechRecognizer(Context context, ComponentName serviceComponent) {
        return new SpeechRecognizer();
    }

    public void setRecognitionListener(RecognitionListener listener) {
        this.listener = listener;
    }

    public void startListening(Intent recognizerIntent) {
        dev.meari.android.Host.notice("SpeechRecognizer.startListening (말 받아 적기 없음)");
        final RecognitionListener told = listener;
        if (told != null) {
            dev.meari.android.Host.mainHandler().post(new Runnable() {
                @Override
                public void run() {
                    told.onError(ERROR_CLIENT);
                }
            });
        }
    }

    public void stopListening() {
    }

    public void cancel() {
    }

    public void destroy() {
    }
}
