/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 *
 * AOSP의 java.math.BigInt는 OpenSSL의 큰 수 계산(기계어 라이브러리)을 감싼 것이라 쓸 수
 * 없다. AOSP의 BigInteger가 기대는 이 클래스의 메서드들을 같은 이름과 뜻으로 새로 썼고,
 * 계산은 런타임(Rust)이 한다.
 */
package java.math;

/**
 * 크기에 한도가 없는 정수. 값은 2의 보수로 적은 바이트들(큰 자리가 먼저)로 들고 있다.
 * 런타임이 돌려준 배열은 다시 고치지 않으므로 복사본끼리 함께 써도 된다.
 */
final class BigInt {
    private static final byte[] ZERO = {0};

    // 런타임의 계산 번호 (binary).
    private static final int ADD = 0;
    private static final int SUBTRACT = 1;
    private static final int MULTIPLY = 2;
    private static final int DIVIDE = 3;
    private static final int REMAINDER = 4;
    private static final int GCD = 5;
    private static final int MODULUS = 6;
    private static final int POWER = 7;
    private static final int MOD_INVERSE = 8;

    /** 값. 아직 정해지지 않았으면 null. */
    private byte[] value;

    /** 글자로 적힌 수(10진이나 16진)를 읽는다. 읽을 수 없으면 null. */
    private static native byte[] parse(String text, int base);

    private static native String format(byte[] value, int base);

    /** 두 수의 계산. 답이 없으면(0으로 나누기, 역원 없음) null. */
    private static native byte[] binary(int operation, byte[] a, byte[] b);

    private static native byte[] modPow(byte[] a, byte[] exponent, byte[] modulus);

    /** n이 양수면 왼쪽으로(곱하기), 음수면 오른쪽으로 민다. 부호는 그대로, 크기만 민다. */
    private static native byte[] shifted(byte[] value, int n);

    private static native byte[] fromMagnitude(byte[] bigEndian, boolean negative);

    private static native byte[] fromInts(int[] littleEndian, boolean negative);

    private static native byte[] magnitude(byte[] value);

    private static native int[] intsMagnitude(byte[] value);

    private static native int bits(byte[] value);

    private static native boolean magnitudeBit(byte[] value, int n);

    private static native boolean probablyPrime(byte[] value, int certainty);

    private static native byte[] randomPrime(int bitLength);

    private static BigInt of(byte[] value) {
        BigInt made = new BigInt();
        made.value = value;
        return made;
    }

    private byte[] value() {
        return value == null ? ZERO : value;
    }

    private static byte[] ofLong(long number) {
        byte[] bytes = new byte[8];
        for (int i = 7; i >= 0; i--) {
            bytes[i] = (byte) number;
            number >>= 8;
        }
        return bytes;
    }

    @Override
    public String toString() {
        return decString();
    }

    /** 값이 정해졌는가 (AOSP에서는 기계어 쪽 핸들. 0이면 없음). */
    long getNativeBIGNUM() {
        return value == null ? 0 : 1;
    }

    static int cmp(BigInt a, BigInt b) {
        return of(binary(SUBTRACT, a.value(), b.value())).sign();
    }

    void putCopy(BigInt from) {
        value = from.value();
    }

    BigInt copy() {
        return of(value());
    }

    void putLongInt(long val) {
        value = ofLong(val);
    }

    /** 부호 없는 64비트 수. neg면 그 수의 음수. */
    void putULongInt(long val, boolean neg) {
        byte[] bytes = new byte[9];
        System.arraycopy(ofLong(val), 0, bytes, 1, 8);
        value = neg ? binary(SUBTRACT, ZERO, bytes) : bytes;
    }

    private NumberFormatException invalidBigInteger(String s) {
        throw new NumberFormatException("Invalid BigInteger: " + s);
    }

    void putDecString(String original) {
        byte[] parsed = parse(checkString(original, 10), 10);
        if (parsed == null) {
            throw invalidBigInteger(original);
        }
        value = parsed;
    }

    void putHexString(String original) {
        byte[] parsed = parse(checkString(original, 16), 16);
        if (parsed == null) {
            throw invalidBigInteger(original);
        }
        value = parsed;
    }

    /**
     * 자바의 규칙에 맞는 수인지 확인하고, 런타임이 읽을 수 있는 글자(ASCII)로 바꾼다:
     * 맨 앞의 '-'나 '+' 하나, 그 뒤에 그 진법의 숫자가 하나 이상.
     */
    String checkString(String s, int base) {
        if (s == null) {
            throw new NullPointerException("s == null");
        }
        int length = s.length();
        int start = 0;
        if (length > 0 && (s.charAt(0) == '+' || s.charAt(0) == '-')) {
            start = 1;
        }
        if (length - start == 0) {
            throw invalidBigInteger(s);
        }
        StringBuilder ascii = new StringBuilder(length);
        if (start == 1 && s.charAt(0) == '-') {
            ascii.append('-');
        }
        for (int i = start; i < length; i++) {
            int digit = Character.digit(s.charAt(i), base);
            if (digit == -1) {
                throw invalidBigInteger(s);
            }
            ascii.append(Character.forDigit(digit, base));
        }
        return ascii.toString();
    }

    void putBigEndian(byte[] a, boolean neg) {
        value = fromMagnitude(a, neg);
    }

    void putLittleEndianInts(int[] a, boolean neg) {
        value = fromInts(a, neg);
    }

    void putBigEndianTwosComplement(byte[] a) {
        value = a.length == 0 ? ZERO : a.clone();
    }

    /** 아래쪽 64비트 (2의 보수). */
    long longInt() {
        byte[] bytes = value();
        long result = bytes[0] < 0 ? -1 : 0;
        for (int i = Math.max(0, bytes.length - 8); i < bytes.length; i++) {
            result = (result << 8) | (bytes[i] & 0xff);
        }
        return result;
    }

    String decString() {
        return format(value(), 10);
    }

    /** 16진 글자 (대문자, 앞의 0 없이). */
    String hexString() {
        return format(value(), 16);
    }

    byte[] bigEndianMagnitude() {
        return magnitude(value());
    }

    /** 크기를 32비트씩, 작은 자리부터. 0이면 null. */
    int[] littleEndianIntsMagnitude() {
        return intsMagnitude(value());
    }

    int sign() {
        byte[] bytes = value();
        if (bytes[0] < 0) {
            return -1;
        }
        for (int i = 0; i < bytes.length; i++) {
            if (bytes[i] != 0) {
                return 1;
            }
        }
        return 0;
    }

    /** 부호를 바꾼다: val이 양수면 양수로, 음수면 음수로, 0이면 그대로. */
    void setSign(int val) {
        int now = sign();
        if ((val > 0 && now < 0) || (val < 0 && now > 0)) {
            value = binary(SUBTRACT, ZERO, value());
        }
    }

    boolean twosCompFitsIntoBytes(int desiredByteCount) {
        int actualByteCount = (bitLength() + 7) / 8;
        return actualByteCount <= desiredByteCount;
    }

    /** 부호 비트를 뺀, 2의 보수로 적는 데 필요한 비트 수. */
    int bitLength() {
        return bits(value());
    }

    /** 크기(절댓값)의 n번째 비트. */
    boolean isBitSet(int n) {
        return magnitudeBit(value(), n);
    }

    // n > 0: 왼쪽으로 (곱하기)
    static BigInt shift(BigInt a, int n) {
        return of(shifted(a.value(), n));
    }

    void shift(int n) {
        value = shifted(value(), n);
    }

    void addPositiveInt(int w) {
        value = binary(ADD, value(), ofLong(w & 0xffffffffL));
    }

    void multiplyByPositiveInt(int w) {
        value = binary(MULTIPLY, value(), ofLong(w & 0xffffffffL));
    }

    /** 크기(절댓값)를 w로 나눈 나머지. */
    static int remainderByPositiveInt(BigInt a, int w) {
        byte[] size = fromMagnitude(magnitude(a.value()), false);
        return (int) of(binary(REMAINDER, size, ofLong(w & 0xffffffffL))).longInt();
    }

    static BigInt addition(BigInt a, BigInt b) {
        return of(binary(ADD, a.value(), b.value()));
    }

    void add(BigInt a) {
        value = binary(ADD, value(), a.value());
    }

    static BigInt subtraction(BigInt a, BigInt b) {
        return of(binary(SUBTRACT, a.value(), b.value()));
    }

    static BigInt gcd(BigInt a, BigInt b) {
        return of(binary(GCD, a.value(), b.value()));
    }

    static BigInt product(BigInt a, BigInt b) {
        return of(binary(MULTIPLY, a.value(), b.value()));
    }

    /** a의 |p| 제곱 (p의 부호는 보지 않는다). */
    static BigInt bigExp(BigInt a, BigInt p) {
        byte[] result = binary(POWER, a.value(), p.value());
        if (result == null) {
            throw new ArithmeticException("BigInteger would overflow supported range");
        }
        return of(result);
    }

    static BigInt exp(BigInt a, int p) {
        BigInt power = new BigInt();
        power.putLongInt(p);
        return bigExp(a, power);
    }

    /** 나눗셈: 몫은 0 쪽으로 버리고, 나머지의 부호는 나뉘는 수를 따른다. */
    static void division(BigInt dividend, BigInt divisor, BigInt quotient, BigInt remainder) {
        if (divisor.sign() == 0) {
            throw new ArithmeticException("BigInteger division by zero");
        }
        if (quotient != null) {
            quotient.value = binary(DIVIDE, dividend.value(), divisor.value());
        }
        if (remainder != null) {
            remainder.value = binary(REMAINDER, dividend.value(), divisor.value());
        }
    }

    /** a를 m으로 나눈, 음수가 아닌 나머지. */
    static BigInt modulus(BigInt a, BigInt m) {
        byte[] result = binary(MODULUS, a.value(), m.value());
        if (result == null) {
            throw new ArithmeticException("BigInteger division by zero");
        }
        return of(result);
    }

    static BigInt modExp(BigInt a, BigInt p, BigInt m) {
        byte[] result = modPow(a.value(), p.value(), m.value());
        if (result == null) {
            throw new ArithmeticException("BigInteger division by zero");
        }
        return of(result);
    }

    static BigInt modInverse(BigInt a, BigInt m) {
        byte[] result = binary(MOD_INVERSE, a.value(), m.value());
        if (result == null) {
            throw new ArithmeticException("BigInteger not invertible");
        }
        return of(result);
    }

    static BigInt generatePrimeDefault(int bitLength) {
        return of(randomPrime(bitLength));
    }

    boolean isPrime(int certainty) {
        return probablyPrime(value(), certainty);
    }
}
