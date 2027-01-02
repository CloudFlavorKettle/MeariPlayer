/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security;

import java.util.Random;

/**
 * 보안용 난수. 수는 이 컴퓨터의 운영체제가 주는 난수에서 온다 (런타임이 묻는다). 씨앗을 줘도
 * 나오는 수가 정해지지 않는다 (씨앗은 받기만 한다). 알고리즘 이름은 가리지 않는다.
 */
public class SecureRandom extends Random {
    private static final long serialVersionUID = 4940670005562187L;

    public SecureRandom() {
        super(0);
    }

    public SecureRandom(byte[] seed) {
        super(0);
    }

    public static SecureRandom getInstance(String algorithm) {
        return new SecureRandom();
    }

    public static SecureRandom getInstance(String algorithm, String provider) {
        return new SecureRandom();
    }

    public static SecureRandom getInstanceStrong() {
        return new SecureRandom();
    }

    public String getAlgorithm() {
        return "SHA1PRNG";
    }

    private static native void nFill(byte[] bytes);

    @Override
    public synchronized void nextBytes(byte[] bytes) {
        if (bytes == null) {
            throw new NullPointerException("bytes == null");
        }
        nFill(bytes);
    }

    @Override
    protected final int next(int numBits) {
        if (numBits <= 0) {
            return 0;
        }
        byte[] four = new byte[4];
        nFill(four);
        int value = (four[0] & 0xFF) << 24 | (four[1] & 0xFF) << 16 | (four[2] & 0xFF) << 8
                | (four[3] & 0xFF);
        return numBits >= 32 ? value : value >>> (32 - numBits);
    }

    @Override
    public synchronized void setSeed(long seed) {
    }

    public synchronized void setSeed(byte[] seed) {
    }

    public byte[] generateSeed(int numBytes) {
        byte[] seed = new byte[numBytes];
        nFill(seed);
        return seed;
    }

    public static byte[] getSeed(int numBytes) {
        byte[] seed = new byte[numBytes];
        nFill(seed);
        return seed;
    }
}
