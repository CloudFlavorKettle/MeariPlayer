/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

/** 이름만 있다. 메아리는 쓰지 않는다. */
public interface SQLiteTransactionListener {
    void onBegin();

    void onCommit();

    void onRollback();
}
