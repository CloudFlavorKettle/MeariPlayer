/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.telephony;

import dev.meari.android.Host;

/** 전화에 관해 묻는 곳. 컴퓨터에는 전화가 없다: 언제나 "통화 없음"이고 번호 등은 모른다. */
public class TelephonyManager {
    public static final int CALL_STATE_IDLE = 0;
    public static final int CALL_STATE_RINGING = 1;
    public static final int CALL_STATE_OFFHOOK = 2;
    public static final int PHONE_TYPE_NONE = 0;
    public static final int SIM_STATE_ABSENT = 1;

    public void listen(PhoneStateListener listener, int events) {
        Host.notice("TelephonyManager.listen (전화가 없습니다)");
    }

    public int getCallState() {
        return CALL_STATE_IDLE;
    }

    public int getPhoneType() {
        return PHONE_TYPE_NONE;
    }

    public int getSimState() {
        return SIM_STATE_ABSENT;
    }

    public String getNetworkOperatorName() {
        return "";
    }

    public String getNetworkCountryIso() {
        return "";
    }

    public String getSimCountryIso() {
        return "";
    }
}
