/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/**
 * 화면을 다루는 스레드에 일을 맡기는 창구. 지금은 만들 수만 있다: 일을 맡기는
 * 메서드(post, sendMessage 등)는 스레드와 함께 들어온다.
 */
public class Handler {
    public Handler() {
    }

    /** 쪽지를 받았을 때 불린다. 앱이 재정의한다. */
    public void handleMessage(Message msg) {
    }

    public final Message obtainMessage() {
        Message message = new Message();
        message.target = this;
        return message;
    }
}
