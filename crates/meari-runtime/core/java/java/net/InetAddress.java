/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

import java.io.Serializable;

/**
 * 인터넷 주소 하나. 메아리는 인터넷에 나가지 않는다: 숫자로 적은 주소와 "localhost"만 알고, 그
 * 밖의 이름은 찾지 못한다 (UnknownHostException).
 */
public class InetAddress implements Serializable {
    private static final long serialVersionUID = 3286316764910316507L;

    final byte[] bytes;
    String hostName;

    InetAddress(byte[] bytes, String hostName) {
        this.bytes = bytes;
        this.hostName = hostName;
    }

    private static InetAddress make(byte[] bytes, String hostName) {
        return bytes.length == 4 ? new Inet4Address(bytes, hostName)
                : new Inet6Address(bytes, hostName);
    }

    /** "1.2.3.4" 꼴이면 그 네 바이트, 아니면 null. */
    private static byte[] parse4(String text) {
        String[] parts = text.split("\\.", -1);
        if (parts.length != 4) {
            return null;
        }
        byte[] out = new byte[4];
        for (int i = 0; i < 4; i++) {
            String part = parts[i];
            if (part.length() == 0 || part.length() > 3) {
                return null;
            }
            int value = 0;
            for (int k = 0; k < part.length(); k++) {
                char c = part.charAt(k);
                if (c < '0' || c > '9') {
                    return null;
                }
                value = value * 10 + (c - '0');
            }
            if (value > 255) {
                return null;
            }
            out[i] = (byte) value;
        }
        return out;
    }

    /** "::1", "fe80::1" 같은 꼴이면 그 열여섯 바이트, 아니면 null. */
    private static byte[] parse6(String text) {
        if (text.startsWith("[") && text.endsWith("]")) {
            text = text.substring(1, text.length() - 1);
        }
        int percent = text.indexOf('%');
        if (percent >= 0) {
            text = text.substring(0, percent);
        }
        if (text.indexOf(':') < 0) {
            return null;
        }
        int gap = text.indexOf("::");
        if (gap >= 0 && text.indexOf("::", gap + 1) >= 0) {
            return null;
        }
        String head = gap < 0 ? text : text.substring(0, gap);
        String tail = gap < 0 ? "" : text.substring(gap + 2);
        String[] first = head.length() == 0 ? new String[0] : head.split(":", -1);
        String[] last = tail.length() == 0 ? new String[0] : tail.split(":", -1);
        int groups = first.length + last.length;
        if (groups > 8 || (gap < 0 && groups != 8)) {
            return null;
        }
        byte[] out = new byte[16];
        for (int i = 0; i < groups; i++) {
            String group = i < first.length ? first[i] : last[i - first.length];
            if (group.length() == 0 || group.length() > 4) {
                return null;
            }
            int value;
            try {
                value = Integer.parseInt(group, 16);
            } catch (NumberFormatException e) {
                return null;
            }
            int at = i < first.length ? i : 8 - (groups - i);
            out[at * 2] = (byte) (value >> 8);
            out[at * 2 + 1] = (byte) value;
        }
        return out;
    }

    private static byte[] parse(String text) {
        byte[] four = parse4(text);
        return four != null ? four : parse6(text);
    }

    /** 숫자로 적은 주소인가. */
    public static boolean isNumeric(String address) {
        return address != null && parse(address) != null;
    }

    public static InetAddress parseNumericAddress(String numericAddress) {
        byte[] bytes = numericAddress == null ? null : parse(numericAddress);
        if (bytes == null) {
            throw new IllegalArgumentException("Not a numeric address: " + numericAddress);
        }
        return make(bytes, null);
    }

    public static InetAddress getLoopbackAddress() {
        return new Inet6Address(new byte[] {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1},
                "localhost");
    }

    public static InetAddress getLocalHost() throws UnknownHostException {
        return new Inet4Address(new byte[] {127, 0, 0, 1}, "localhost");
    }

    public static InetAddress getByName(String host) throws UnknownHostException {
        return getAllByName(host)[0];
    }

    public static InetAddress[] getAllByName(String host) throws UnknownHostException {
        if (host == null || host.length() == 0 || host.equals("localhost")) {
            return new InetAddress[] {new Inet4Address(new byte[] {127, 0, 0, 1}, "localhost")};
        }
        byte[] bytes = parse(host);
        if (bytes != null) {
            return new InetAddress[] {make(bytes, null)};
        }
        // 이름을 주소로 바꿔 줄 곳이 없다.
        throw new UnknownHostException("Unable to resolve host \"" + host
                + "\": No address associated with hostname");
    }

    public static InetAddress getByAddress(byte[] ipAddress) throws UnknownHostException {
        return getByAddress(null, ipAddress);
    }

    public static InetAddress getByAddress(String hostName, byte[] ipAddress)
            throws UnknownHostException {
        if (ipAddress == null || (ipAddress.length != 4 && ipAddress.length != 16)) {
            throw new UnknownHostException("Address is neither 4 or 16 bytes");
        }
        return make(ipAddress.clone(), hostName);
    }

    public byte[] getAddress() {
        return bytes.clone();
    }

    public String getHostAddress() {
        StringBuilder out = new StringBuilder();
        if (bytes.length == 4) {
            for (int i = 0; i < 4; i++) {
                if (i > 0) {
                    out.append('.');
                }
                out.append(bytes[i] & 0xff);
            }
        } else {
            for (int i = 0; i < 8; i++) {
                if (i > 0) {
                    out.append(':');
                }
                out.append(Integer.toHexString(((bytes[i * 2] & 0xff) << 8) | (bytes[i * 2 + 1] & 0xff)));
            }
        }
        return out.toString();
    }

    public String getHostName() {
        return hostName != null ? hostName : getHostAddress();
    }

    public String getCanonicalHostName() {
        return getHostName();
    }

    /** 이름을 알면 이름, 모르면 숫자 주소 (이름을 찾아 나서지 않는다). */
    String getHostString() {
        return getHostName();
    }

    public boolean isAnyLocalAddress() {
        for (int i = 0; i < bytes.length; i++) {
            if (bytes[i] != 0) {
                return false;
            }
        }
        return true;
    }

    public boolean isLoopbackAddress() {
        if (bytes.length == 4) {
            return bytes[0] == 127;
        }
        for (int i = 0; i < 15; i++) {
            if (bytes[i] != 0) {
                return false;
            }
        }
        return bytes[15] == 1;
    }

    public boolean isLinkLocalAddress() {
        if (bytes.length == 4) {
            return (bytes[0] & 0xff) == 169 && (bytes[1] & 0xff) == 254;
        }
        return (bytes[0] & 0xff) == 0xfe && (bytes[1] & 0xc0) == 0x80;
    }

    public boolean isSiteLocalAddress() {
        if (bytes.length == 4) {
            int a = bytes[0] & 0xff;
            int b = bytes[1] & 0xff;
            return a == 10 || (a == 172 && (b & 0xf0) == 16) || (a == 192 && b == 168);
        }
        return (bytes[0] & 0xff) == 0xfe && (bytes[1] & 0xc0) == 0xc0;
    }

    public boolean isMulticastAddress() {
        if (bytes.length == 4) {
            return (bytes[0] & 0xf0) == 0xe0;
        }
        return (bytes[0] & 0xff) == 0xff;
    }

    /** 닿는지 알아보기: 나갈 길이 없으니 자기 자신만 닿는다. */
    public boolean isReachable(int timeout) throws java.io.IOException {
        return isLoopbackAddress();
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof InetAddress
                && java.util.Arrays.equals(bytes, ((InetAddress) other).bytes);
    }

    @Override
    public int hashCode() {
        return java.util.Arrays.hashCode(bytes);
    }

    @Override
    public String toString() {
        return (hostName == null ? "" : hostName) + "/" + getHostAddress();
    }
}
