/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.speech.tts;

/** 글 읽어 주기가 어디까지 갔는지 듣는 것. 메아리는 글을 읽어 주지 못해 부르지 않는다. */
public abstract class UtteranceProgressListener {
    public abstract void onStart(String utteranceId);

    public abstract void onDone(String utteranceId);

    public abstract void onError(String utteranceId);

    public void onError(String utteranceId, int errorCode) {
        onError(utteranceId);
    }

    public void onStop(String utteranceId, boolean interrupted) {
    }
}
