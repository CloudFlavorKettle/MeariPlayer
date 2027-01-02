/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.hardware.fingerprint;

import android.os.CancellationSignal;
import android.os.Handler;

/** 지문 읽기. 컴퓨터에는 그 장치가 없다고 답한다. */
public class FingerprintManager {
    public static final int FINGERPRINT_ERROR_HW_UNAVAILABLE = 1;
    public static final int FINGERPRINT_ERROR_CANCELED = 5;
    public static final int FINGERPRINT_ERROR_LOCKOUT = 7;

    /** 지문으로 풀 암호 객체. 메아리에는 암호 부품이 없어 만들 길이 없다. */
    public static final class CryptoObject {
        private CryptoObject() {
        }
    }

    public static class AuthenticationResult {
        public CryptoObject getCryptoObject() {
            return null;
        }
    }

    public abstract static class AuthenticationCallback {
        public void onAuthenticationError(int errorCode, CharSequence errString) {
        }

        public void onAuthenticationHelp(int helpCode, CharSequence helpString) {
        }

        public void onAuthenticationSucceeded(AuthenticationResult result) {
        }

        public void onAuthenticationFailed() {
        }
    }

    public boolean isHardwareDetected() {
        return false;
    }

    public boolean hasEnrolledFingerprints() {
        return false;
    }

    public void authenticate(CryptoObject crypto, CancellationSignal cancel, int flags,
            final AuthenticationCallback callback, Handler handler) {
        dev.meari.android.Host.notice("FingerprintManager.authenticate (지문 장치 없음)");
        if (callback != null) {
            dev.meari.android.Host.mainHandler().post(new Runnable() {
                @Override
                public void run() {
                    callback.onAuthenticationError(FINGERPRINT_ERROR_HW_UNAVAILABLE,
                            "Fingerprint hardware not available.");
                }
            });
        }
    }
}
