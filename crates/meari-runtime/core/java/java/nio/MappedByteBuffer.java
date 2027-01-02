/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio;

/**
 * 파일을 메모리에 이은 것. 메아리에서는 잇지 않고 그 부분을 읽어 들인 바이트들이다: 여기에 쓴
 * 것은 파일에 가지 않는다.
 */
public class MappedByteBuffer extends ByteBuffer {
    /** 메아리 안에서만 쓴다. */
    public MappedByteBuffer(byte[] data) {
        super(data, 0, data.length);
    }

    public final boolean isLoaded() {
        return true;
    }

    public final MappedByteBuffer load() {
        return this;
    }

    public final MappedByteBuffer force() {
        return this;
    }
}
