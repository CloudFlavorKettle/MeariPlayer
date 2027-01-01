/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database;

import android.database.sqlite.SQLiteDatabase;

/** 데이터베이스 파일이 망가졌을 때 불리는 것. 메아리는 부르지 않는다 (예외만 던진다). */
public interface DatabaseErrorHandler {
    void onCorruption(SQLiteDatabase dbObj);
}
