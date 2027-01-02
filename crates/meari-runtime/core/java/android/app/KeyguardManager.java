/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

/** 잠금 화면을 묻는 창구. 메아리에는 잠금 화면이 없다: 언제나 풀려 있다. */
public class KeyguardManager {
    public interface OnKeyguardExitResult {
        void onKeyguardExitResult(boolean success);
    }

    public abstract static class KeyguardDismissCallback {
        public void onDismissError() {
        }

        public void onDismissSucceeded() {
        }

        public void onDismissCancelled() {
        }
    }

    public class KeyguardLock {
        public void disableKeyguard() {
        }

        public void reenableKeyguard() {
        }
    }

    public KeyguardLock newKeyguardLock(String tag) {
        return new KeyguardLock();
    }

    public boolean isKeyguardLocked() {
        return false;
    }

    public boolean isKeyguardSecure() {
        return false;
    }

    public boolean inKeyguardRestrictedInputMode() {
        return false;
    }

    public boolean isDeviceLocked() {
        return false;
    }

    public boolean isDeviceSecure() {
        return false;
    }

    public void requestDismissKeyguard(Activity activity, KeyguardDismissCallback callback) {
        if (callback != null) {
            callback.onDismissSucceeded();
        }
    }

    public void exitKeyguardSecurely(OnKeyguardExitResult callback) {
        if (callback != null) {
            callback.onKeyguardExitResult(true);
        }
    }
}
