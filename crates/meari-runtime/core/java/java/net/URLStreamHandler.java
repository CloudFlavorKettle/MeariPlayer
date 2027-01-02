/*
 * 메아리 플레이어의 자바 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

import java.io.IOException;

/** 주소의 종류(http 등)마다 잇는 방법을 정하는 것. 메아리는 쓰지 않는다. */
public abstract class URLStreamHandler {
    protected abstract URLConnection openConnection(URL u) throws IOException;
}
