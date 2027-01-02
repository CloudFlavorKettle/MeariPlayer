/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio.channels;

import java.io.Closeable;
import java.io.IOException;

/** 바이트가 오가는 길. */
public interface Channel extends Closeable {
    boolean isOpen();

    void close() throws IOException;
}
