/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio.channels;

import java.io.IOException;
import java.nio.ByteBuffer;

/** 쓸 수 있는 길. */
public interface WritableByteChannel extends Channel {
    /** 버퍼에 남은 것을 쓴다. 쓴 수. */
    int write(ByteBuffer buffer) throws IOException;
}
