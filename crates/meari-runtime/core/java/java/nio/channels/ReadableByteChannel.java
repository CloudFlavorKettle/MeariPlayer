/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio.channels;

import java.io.IOException;
import java.nio.ByteBuffer;

/** 읽을 수 있는 길. */
public interface ReadableByteChannel extends Channel {
    /** 버퍼의 남은 자리만큼 읽는다. 읽은 수, 끝이면 -1. */
    int read(ByteBuffer buffer) throws IOException;
}
