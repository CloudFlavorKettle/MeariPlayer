/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.telephony;

/** 전화 상태를 듣는 것. 컴퓨터에는 전화가 없어서 불리지 않는다. */
public class PhoneStateListener {
    public static final int LISTEN_NONE = 0;
    public static final int LISTEN_CALL_STATE = 32;

    public void onCallStateChanged(int state, String incomingNumber) {
    }
}
