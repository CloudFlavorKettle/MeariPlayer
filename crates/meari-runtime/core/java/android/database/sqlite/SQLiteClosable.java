/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

import java.io.Closeable;

/** 닫을 수 있는 데이터베이스 부품의 뿌리. */
public abstract class SQLiteClosable implements Closeable {
    private int references = 1;

    protected abstract void onAllReferencesReleased();

    public void acquireReference() {
        if (references <= 0) {
            throw new IllegalStateException(
                    "attempt to re-open an already-closed object: " + this);
        }
        references++;
    }

    public void releaseReference() {
        if (references > 0 && --references == 0) {
            onAllReferencesReleased();
        }
    }

    public void close() {
        releaseReference();
    }
}
