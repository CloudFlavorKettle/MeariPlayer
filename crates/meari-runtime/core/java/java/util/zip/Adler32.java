/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.zip;

/** Adler-32 검사 값 (zlib에 쓰이는 것). */
public class Adler32 implements Checksum {
    private static final int BASE = 65521;

    private int a = 1;
    private int b;

    public long getValue() {
        return ((long) b << 16 | a) & 0xFFFFFFFFL;
    }

    public void reset() {
        a = 1;
        b = 0;
    }

    public void update(int val) {
        a = (a + (val & 0xFF)) % BASE;
        b = (b + a) % BASE;
    }

    public void update(byte[] buf) {
        update(buf, 0, buf.length);
    }

    public void update(byte[] buf, int off, int nbytes) {
        if (off < 0 || nbytes < 0 || off > buf.length - nbytes) {
            throw new ArrayIndexOutOfBoundsException();
        }
        for (int i = off; i < off + nbytes; i++) {
            a = (a + (buf[i] & 0xFF)) % BASE;
            b = (b + a) % BASE;
        }
    }
}
