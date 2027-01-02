/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util;

import java.io.Serializable;

/**
 * 고유 번호(128비트). 이름으로 만드는 것(nameUUIDFromBytes)은 MD5가 없어서 없다.
 * 마구잡이로 만드는 것은 보안용 난수가 아니라 {@link Random}을 쓴다.
 */
public final class UUID implements Serializable, Comparable<UUID> {
    private static final long serialVersionUID = -4856846361193249489L;
    private static Random random;

    private final long mostSigBits;
    private final long leastSigBits;

    public UUID(long mostSigBits, long leastSigBits) {
        this.mostSigBits = mostSigBits;
        this.leastSigBits = leastSigBits;
    }

    public static synchronized UUID randomUUID() {
        if (random == null) {
            random = new Random(System.nanoTime() ^ System.currentTimeMillis());
        }
        long most = random.nextLong();
        long least = random.nextLong();
        // 판(4: 마구잡이)과 갈래(IETF) 표시.
        most = (most & 0xFFFFFFFFFFFF0FFFL) | 0x0000000000004000L;
        least = (least & 0x3FFFFFFFFFFFFFFFL) | 0x8000000000000000L;
        return new UUID(most, least);
    }

    public static UUID fromString(String uuid) {
        if (uuid == null) {
            throw new NullPointerException("uuid == null");
        }
        String[] parts = uuid.split("-");
        if (parts.length != 5) {
            throw new IllegalArgumentException("Invalid UUID: " + uuid);
        }
        long[] values = new long[5];
        for (int i = 0; i < 5; i++) {
            if (parts[i].length() == 0 || parts[i].charAt(0) == '-'
                    || parts[i].charAt(0) == '+') {
                throw new IllegalArgumentException("Invalid UUID: " + uuid);
            }
            try {
                values[i] = Long.parseLong(parts[i], 16);
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Invalid UUID: " + uuid);
            }
        }
        long most = (values[0] << 32) | ((values[1] & 0xFFFFL) << 16) | (values[2] & 0xFFFFL);
        long least = ((values[3] & 0xFFFFL) << 48) | (values[4] & 0xFFFFFFFFFFFFL);
        return new UUID(most, least);
    }

    public long getLeastSignificantBits() {
        return leastSigBits;
    }

    public long getMostSignificantBits() {
        return mostSigBits;
    }

    public int version() {
        return (int) ((mostSigBits >>> 12) & 0xF);
    }

    public int variant() {
        if ((leastSigBits & 0x8000000000000000L) == 0) {
            return 0;
        }
        if ((leastSigBits & 0x4000000000000000L) != 0) {
            return (int) ((leastSigBits & 0xE000000000000000L) >>> 61);
        }
        return 2;
    }

    @Override
    public int compareTo(UUID uuid) {
        if (mostSigBits != uuid.mostSigBits) {
            return mostSigBits < uuid.mostSigBits ? -1 : 1;
        }
        if (leastSigBits != uuid.leastSigBits) {
            return leastSigBits < uuid.leastSigBits ? -1 : 1;
        }
        return 0;
    }

    @Override
    public boolean equals(Object object) {
        if (!(object instanceof UUID)) {
            return false;
        }
        UUID other = (UUID) object;
        return mostSigBits == other.mostSigBits && leastSigBits == other.leastSigBits;
    }

    @Override
    public int hashCode() {
        long mixed = mostSigBits ^ leastSigBits;
        return (int) (mixed >>> 32) ^ (int) mixed;
    }

    private static void hex(StringBuilder out, long value, int digits) {
        for (int shift = (digits - 1) * 4; shift >= 0; shift -= 4) {
            out.append("0123456789abcdef".charAt((int) ((value >>> shift) & 0xF)));
        }
    }

    @Override
    public String toString() {
        StringBuilder out = new StringBuilder(36);
        hex(out, mostSigBits >>> 32, 8);
        out.append('-');
        hex(out, mostSigBits >>> 16, 4);
        out.append('-');
        hex(out, mostSigBits, 4);
        out.append('-');
        hex(out, leastSigBits >>> 48, 4);
        out.append('-');
        hex(out, leastSigBits, 12);
        return out.toString();
    }
}
