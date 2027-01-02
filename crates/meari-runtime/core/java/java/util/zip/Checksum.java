/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.zip;

/** 바이트들의 검사 값을 셈하는 것. */
public interface Checksum {
    long getValue();

    void reset();

    void update(byte[] buf, int off, int nbytes);

    void update(int val);
}
