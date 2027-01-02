/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio;

/** 버퍼를 잘못 썼을 때 (넘치게 쓰기, 모자라게 읽기, 표시 없이 되돌리기). */
public class BufferUnderflowException extends RuntimeException {
    public BufferUnderflowException() {
    }
}
