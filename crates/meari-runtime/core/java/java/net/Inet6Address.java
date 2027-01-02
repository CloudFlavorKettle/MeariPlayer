/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

/** 열여섯 바이트짜리 인터넷 주소. */
public final class Inet6Address extends InetAddress {
    private static final long serialVersionUID = 6880410070516793377L;

    public static final InetAddress ANY = new Inet6Address(new byte[16], null);
    public static final InetAddress LOOPBACK = new Inet6Address(
            new byte[] {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1}, "localhost");

    Inet6Address(byte[] bytes, String hostName) {
        super(bytes, hostName);
    }

    public int getScopeId() {
        return 0;
    }

    public boolean isIPv4CompatibleAddress() {
        for (int i = 0; i < 12; i++) {
            if (bytes[i] != 0) {
                return false;
            }
        }
        return true;
    }
}
