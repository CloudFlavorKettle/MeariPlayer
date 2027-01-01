/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

/** 지나온 문서들의 목록. 메아리는 내주지 않는다 (이름만 있다). */
public class WebBackForwardList {
    WebBackForwardList() {
    }

    public int getCurrentIndex() {
        return -1;
    }

    public int getSize() {
        return 0;
    }
}
