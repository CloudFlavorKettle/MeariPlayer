/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/**
 * 줄(Looper)의 쪽지 묶음을 앱에 보여 주는 얼굴. 한가할 때 부를 일(IdleHandler)은 맡긴 뒤 그 줄의
 * 다음 차례에 한 번 부르고, 계속 남겠다고(true) 해도 다시 부르지 않는다.
 */
public final class MessageQueue {
    public interface IdleHandler {
        boolean queueIdle();
    }

    private final Looper looper;

    MessageQueue(Looper looper) {
        this.looper = looper;
    }

    public void addIdleHandler(final IdleHandler handler) {
        if (handler == null) {
            throw new NullPointerException("Can't add a null IdleHandler");
        }
        new Handler(looper).post(new Runnable() {
            @Override
            public void run() {
                handler.queueIdle();
            }
        });
    }

    public void removeIdleHandler(IdleHandler handler) {
    }

    public boolean isIdle() {
        return looper != Looper.getMainLooper() && looper.idle();
    }
}
