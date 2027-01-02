/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

/** 네 바이트짜리 인터넷 주소. */
public final class Inet4Address extends InetAddress {
    private static final long serialVersionUID = 3286316764910316507L;

    public static final InetAddress ANY = new Inet4Address(new byte[] {0, 0, 0, 0}, null);
    public static final InetAddress ALL = new Inet4Address(
            new byte[] {(byte) 255, (byte) 255, (byte) 255, (byte) 255}, null);
    public static final InetAddress LOOPBACK = new Inet4Address(new byte[] {127, 0, 0, 1},
            "localhost");

    Inet4Address(byte[] bytes, String hostName) {
        super(bytes, hostName);
    }
}
