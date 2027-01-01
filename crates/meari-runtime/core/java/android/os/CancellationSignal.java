/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 오래 걸리는 일을 그만두라고 알리는 것. 메아리의 부품들은 보지 않는다. */
public final class CancellationSignal {
    private boolean canceled;

    public boolean isCanceled() {
        return canceled;
    }

    public void throwIfCanceled() {
        if (canceled) {
            throw new RuntimeException("The operation has been canceled.");
        }
    }

    public void cancel() {
        canceled = true;
    }
}
