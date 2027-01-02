/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

/** 설정이 바뀌거나 메모리가 모자랄 때 듣는 것. 메아리는 부르지 않는다. */
public interface ComponentCallbacks {
    void onConfigurationChanged(android.content.res.Configuration newConfig);

    void onLowMemory();
}
