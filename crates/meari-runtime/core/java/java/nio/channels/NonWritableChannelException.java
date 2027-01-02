/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio.channels;

/** 쓸 수 없는 길에 쓰려고 했다. */
public class NonWritableChannelException extends IllegalStateException {
    public NonWritableChannelException() {
    }
}
