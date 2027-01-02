/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.zip;

/** CRC-32 검사 값 (zip, PNG 등에 쓰이는 것). 공개된 알고리즘을 표 하나로 구현했다. */
public class CRC32 implements Checksum {
    private static final int[] TABLE = new int[256];

    static {
        for (int n = 0; n < 256; n++) {
            int c = n;
            for (int k = 0; k < 8; k++) {
                c = (c & 1) != 0 ? 0xEDB88320 ^ (c >>> 1) : c >>> 1;
            }
            TABLE[n] = c;
        }
    }

    private int crc;

    public long getValue() {
        return crc & 0xFFFFFFFFL;
    }

    public void reset() {
        crc = 0;
    }

    public void update(int val) {
        int c = ~crc;
        c = TABLE[(c ^ val) & 0xFF] ^ (c >>> 8);
        crc = ~c;
    }

    public void update(byte[] buf) {
        update(buf, 0, buf.length);
    }

    public void update(byte[] buf, int off, int nbytes) {
        if (off < 0 || nbytes < 0 || off > buf.length - nbytes) {
            throw new ArrayIndexOutOfBoundsException();
        }
        int c = ~crc;
        for (int i = off; i < off + nbytes; i++) {
            c = TABLE[(c ^ buf[i]) & 0xFF] ^ (c >>> 8);
        }
        crc = ~c;
    }
}
