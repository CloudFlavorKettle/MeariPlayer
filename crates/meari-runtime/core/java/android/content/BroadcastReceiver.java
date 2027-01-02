/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.os.Bundle;

/** 방송(앱 안에서 보낸 Intent)을 받는 것. */
public abstract class BroadcastReceiver {
    /** goAsync가 돌려주는 것. 메아리에서는 받는 일이 언제나 그 자리에서 끝난다. */
    public static class PendingResult {
        public final void finish() {
        }

        public final void setResultCode(int code) {
        }

        public final int getResultCode() {
            return 0;
        }

        public final void setResultData(String data) {
        }

        public final String getResultData() {
            return null;
        }

        public final void abortBroadcast() {
        }
    }

    private int resultCode;
    private String resultData;
    private Bundle resultExtras;

    public BroadcastReceiver() {
    }

    public abstract void onReceive(Context context, Intent intent);

    public final PendingResult goAsync() {
        return new PendingResult();
    }

    public final void setResultCode(int code) {
        resultCode = code;
    }

    public final int getResultCode() {
        return resultCode;
    }

    public final void setResultData(String data) {
        resultData = data;
    }

    public final String getResultData() {
        return resultData;
    }

    public final void setResultExtras(Bundle extras) {
        resultExtras = extras;
    }

    public final Bundle getResultExtras(boolean makeMap) {
        if (resultExtras == null && makeMap) {
            resultExtras = new Bundle();
        }
        return resultExtras;
    }

    public final void setResult(int code, String data, Bundle extras) {
        resultCode = code;
        resultData = data;
        resultExtras = extras;
    }

    public final void abortBroadcast() {
    }

    public final boolean isOrderedBroadcast() {
        return false;
    }

    public final boolean isInitialStickyBroadcast() {
        return false;
    }
}
