package dev.meari.interp;

/**
 * 해석기 검사용 프로그램. `public static String 이름()` 꼴의 메서드 하나가 검사 하나다.
 * 같은 메서드를 진짜 자바(JVM)에서 돌린 결과가 tests/fixtures/interp.expected.txt에
 * 있고, 메아리 런타임이 같은 결과를 내는지 비교한다.
 *
 * 메아리에 아직 없는 자바 부품(컬렉션, Integer 등)은 쓰지 않는다. 가상 머신이 스스로
 * 던지는 예외의 메시지는 구현마다 다르므로 클래스 이름만 본다.
 */
public class Cases {
    // ---- 정수 ----

    public static String intArithmetic() {
        int max = Integer.MAX_VALUE, min = Integer.MIN_VALUE;
        return (max + 1) + " " + (min - 1) + " " + (max * 2) + " " + (min / -1) + " " + (min % -1)
                + " " + (-7 / 2) + " " + (-7 % 2) + " " + (7 / -2) + " " + (7 % -2) + " " + (-min);
    }

    public static String intBits() {
        int x = 0xF0F0A5C3;
        return (x & 0xFF00) + " " + (x | 0x0F0F) + " " + (x ^ -1) + " " + (~x) + " " + (x << 4)
                + " " + (x >> 4) + " " + (x >>> 4) + " " + (x << 36) + " " + (x >> 33) + " "
                + (x >>> -1) + " " + (1 << 31) + " " + (-1 >>> 31);
    }

    public static String intLiteralOps() {
        int x = 1000;
        int a = x + 100000, b = 100000 - x, c = x * 300, d = x / 7, e = x % 7;
        int f = 70 - x, g = x & 0x3ff, h = x | 0x10000, i = x ^ 0x5555;
        x += 5; x -= 3; x *= 3; x /= 4; x %= 100; x <<= 3; x >>= 1; x >>>= 1; x &= 0x7f; x |= 64; x ^= 3;
        return a + " " + b + " " + c + " " + d + " " + e + " " + f + " " + g + " " + h + " " + i + " " + x;
    }

    public static String narrowing() {
        int x = 0x12345678;
        byte b = (byte) x; short s = (short) x; char c = (char) x;
        byte nb = (byte) 200; short ns = (short) 40000; char nc = (char) -1;
        b += 100; s += 30000; c += 1;
        return b + " " + s + " " + (int) c + " " + nb + " " + ns + " " + (int) nc;
    }

    // ---- long ----

    public static String longArithmetic() {
        long max = Long.MAX_VALUE, min = Long.MIN_VALUE, big = 123456789012345L;
        return (max + 1) + " " + (min - 1) + " " + (big * 1000003) + " " + (big / 977) + " "
                + (big % 977) + " " + (min / -1) + " " + (-big / 10) + " " + (-big % 10) + " " + (-big);
    }

    public static String longBits() {
        long x = 0xF0F0A5C3DEADBEEFL;
        int n = 68;
        return (x & 0xFFFF0000L) + " " + (x | 1L) + " " + (x ^ -1L) + " " + (~x) + " " + (x << 8)
                + " " + (x >> 8) + " " + (x >>> 8) + " " + (x << n) + " " + (x >>> n) + " " + (1L << 63);
    }

    public static String longCompare() {
        long a = 5_000_000_000L, b = -5_000_000_000L;
        String r = "";
        r += (a > b) + " " + (a < b) + " " + (a == b) + " " + (a != b) + " " + (a >= a) + " " + (b <= a);
        long sum = 0;
        for (long i = a; i < a + 5; i++) sum += i;
        return r + " " + sum;
    }

    public static String longCalls() {
        return addLongs(1, 10_000_000_000L, 2, -3L) + " " + mixed(7, 2.5, 3L, 1.5f, 'x');
    }

    static long addLongs(int a, long b, int c, long d) { return a + b + c + d; }

    static String mixed(int a, double b, long c, float d, char e) {
        return a + "/" + b + "/" + c + "/" + d + "/" + e;
    }

    // ---- 실수 ----

    public static String floatArithmetic() {
        float a = 7.5f, b = 2.25f;
        double c = 7.5, d = 2.25;
        return (a + b) + " " + (a - b) + " " + (a * b) + " " + (a / b) + " " + (a % b) + " " + (-a)
                + " " + (c + d) + " " + (c - d) + " " + (c * d) + " " + (c / d) + " " + (c % d) + " " + (-c)
                + " " + (0.1 + 0.2) + " " + (0.1f + 0.2f) + " " + (1.0 / 3) + " " + (1.0f / 3);
    }

    public static String floatSpecial() {
        double zero = 0.0, nan = zero / zero, inf = 1 / zero;
        float fzero = 0f, fnan = fzero / fzero;
        return nan + " " + inf + " " + (-inf) + " " + (-zero) + " " + (nan == nan) + " " + (nan != nan)
                + " " + (nan < 1) + " " + (nan > 1) + " " + (nan <= 1) + " " + (nan >= 1) + " "
                + (fnan < 1) + " " + (fnan >= 1) + " " + (inf > 1e308) + " " + (5 % zero) + " " + fnan;
    }

    public static String floatFormat() {
        return 1.0 + " " + 100.0 + " " + 1234567.0 + " " + 12345678.0 + " " + 0.001 + " " + 0.0001
                + " " + 1.5e300 + " " + 3.0e-10 + " " + 123.456 + " " + 1.0f + " " + 1.0e10f + " "
                + 3.14159f + " " + 0.00025f + " " + (double) 16777217 + " " + (float) 16777217;
    }

    public static String conversions() {
        double big = 1e20, neg = -1e20, frac = -3.99, nan = 0.0 / (big - big);
        float fbig = 1e20f;
        int i = 123456789; long l = 1234567890123456789L;
        return (int) big + " " + (int) neg + " " + (int) frac + " " + (int) nan + " " + (long) big
                + " " + (long) neg + " " + (long) nan + " " + (int) fbig + " " + (long) fbig + " "
                + (float) i + " " + (double) i + " " + (float) l + " " + (double) l + " " + (int) l
                + " " + (long) i + " " + (float) 0.1 + " " + (double) 0.1f + " " + (int) 3.99f;
    }

    // ---- 조건문과 반복문 ----

    public static String loops() {
        int sum = 0;
        for (int i = 1; i <= 100; i++) sum += i;
        int n = 27, steps = 0;
        while (n != 1) { n = (n % 2 == 0) ? n / 2 : 3 * n + 1; steps++; }
        int k = 0;
        do { k += 3; } while (k < 20);
        int found = -1;
        outer:
        for (int i = 2; i < 50; i++) {
            for (int j = 2; j < i; j++) {
                if (i % j == 0) continue outer;
                if (i * j > 300) { found = i; break outer; }
            }
        }
        return sum + " " + steps + " " + k + " " + found;
    }

    public static String primes() {
        boolean[] composite = new boolean[200];
        StringBuilder out = new StringBuilder();
        int count = 0;
        for (int i = 2; i < composite.length; i++) {
            if (composite[i]) continue;
            count++;
            if (i < 40) out.append(i).append(',');
            for (int j = i * i; j < composite.length; j += i) composite[j] = true;
        }
        return out.toString() + count;
    }

    public static String recursion() {
        return fib(20) + " " + gcd(1071, 462) + " " + factorial(20) + " " + sumTo(3000) + " " + ackermann(2, 3);
    }

    static int fib(int n) { return n < 2 ? n : fib(n - 1) + fib(n - 2); }
    static int gcd(int a, int b) { return b == 0 ? a : gcd(b, a % b); }
    static long factorial(int n) { return n <= 1 ? 1 : n * factorial(n - 1); }
    static int sumTo(int n) { return n == 0 ? 0 : n + sumTo(n - 1); }
    static int ackermann(int m, int n) {
        if (m == 0) return n + 1;
        if (n == 0) return ackermann(m - 1, 1);
        return ackermann(m - 1, ackermann(m, n - 1));
    }

    public static String switches() {
        StringBuilder out = new StringBuilder();
        for (int i = -1; i <= 6; i++) out.append(dense(i));
        out.append(' ');
        int[] keys = {-1000, 0, 7, 100, 5000, 123456, 8};
        for (int key : keys) out.append(sparse(key));
        out.append(' ');
        String[] words = {"사과", "배", "감", "apple", ""};
        for (String word : words) out.append(byString(word));
        return out.toString();
    }

    static String dense(int x) {
        switch (x) {
            case 0: return "a";
            case 1: return "b";
            case 2:
            case 3: return "c";
            case 4: return "d";
            case 5: return "e";
            default: return "?";
        }
    }

    static char sparse(int x) {
        char result;
        switch (x) {
            case -1000: result = 'm'; break;
            case 7: result = 's'; break;
            case 100: result = 'h'; break;
            case 5000: result = 't'; break;
            case 123456: result = 'x'; break;
            default: result = '-';
        }
        return result;
    }

    static int byString(String s) {
        switch (s) {
            case "사과": return 1;
            case "배": return 2;
            case "apple": return 3;
            default: return 0;
        }
    }

    public static String conditions() {
        Object a = "x", b = "x", c = new Object(), none = null;
        int x = 5, y = -5;
        String r = "";
        r += (a == b) + " " + (a != c) + " " + (none == null) + " " + (c != null) + " " + (a == none);
        r += " " + (x > 0 && y < 0) + " " + (x < 0 || y < 0) + " " + !(x == 5) + " " + (x >= 5 ? "ge" : "lt");
        r += " " + (y <= -5) + " " + (y > 0) + " " + (x < y) + " " + (x != y);
        boolean flag = x > 3;
        flag ^= true; flag |= y < 0; flag &= x == 5;
        return r + " " + flag;
    }

    // ---- 배열 ----

    public static String arrays() {
        int[] ints = {5, 3, 9, 1, 7};
        for (int i = 0; i < ints.length; i++)
            for (int j = i + 1; j < ints.length; j++)
                if (ints[j] < ints[i]) { int t = ints[i]; ints[i] = ints[j]; ints[j] = t; }
        StringBuilder out = new StringBuilder();
        for (int v : ints) out.append(v);
        long[] longs = {1L, -2L, 3_000_000_000L};
        double[] doubles = {0.5, 1.5, -2.0};
        float[] floats = {1.5f, 2.5f};
        byte[] bytes = {1, -2, 127, -128};
        short[] shorts = {300, -300};
        char[] chars = {'가', 'b', '3'};
        boolean[] flags = {true, false, true};
        long total = 0; for (long v : longs) total += v;
        double dsum = 0; for (double v : doubles) dsum += v;
        bytes[0] += bytes[2]; shorts[1] *= 2; chars[1]++; longs[0] <<= 40; floats[1] /= 2; doubles[0]++;
        return out + " " + total + " " + dsum + " " + floats[0] + floats[1] + " " + bytes[0] + bytes[3] + " "
                + shorts[0] + shorts[1] + " " + chars[0] + chars[1] + chars[2] + " " + flags[0] + flags[1]
                + " " + longs[0] + " " + doubles[0] + " " + new int[0].length + " " + new String[3][0].length;
    }

    public static String arrayDefaults() {
        int[] i = new int[2]; long[] l = new long[2]; double[] d = new double[2]; float[] f = new float[2];
        boolean[] z = new boolean[2]; char[] c = new char[2]; String[] s = new String[2]; byte[] b = new byte[2];
        return i[1] + " " + l[1] + " " + d[1] + " " + f[1] + " " + z[1] + " " + (int) c[1] + " " + s[1] + " " + b[1];
    }

    public static String arrays2d() {
        int[][] grid = new int[3][4];
        for (int r = 0; r < 3; r++) for (int c = 0; c < 4; c++) grid[r][c] = r * 10 + c;
        String[][] names = new String[2][2];
        names[1][0] = "x";
        int[][] jagged = new int[3][];
        for (int r = 0; r < 3; r++) jagged[r] = new int[r + 1];
        int[][] literal = {{1, 2}, {3}, {}};
        long[][][] cube = new long[2][3][2];
        cube[1][2][1] = 9;
        Object asObject = grid;
        return grid[2][3] + " " + grid.length + grid[0].length + " " + names[1][0] + names[0][1] + " "
                + jagged[2].length + " " + literal[0][1] + literal[1][0] + literal[2].length + " "
                + cube[1][2][1] + cube[0][0][0] + " " + (asObject instanceof int[][]) + (asObject instanceof Object[])
                + (asObject instanceof int[]) + " " + grid.getClass().getName() + " " + names.getClass().getName();
    }

    public static String arrayClone() {
        int[] a = {1, 2, 3};
        int[] b = a.clone();
        b[0] = 9;
        String[] s = {"a", "b"};
        String[] t = s.clone();
        return a[0] + "" + b[0] + b.length + " " + (s != t) + (s[1] == t[1]);
    }

    static int sum(int... values) { int s = 0; for (int v : values) s += v; return s; }

    public static String varargs() {
        return sum() + " " + sum(1) + " " + sum(1, 2, 3, 4, 5, 6, 7);
    }

    // ---- 문자열 ----

    public static String strings() {
        String s = "메아리 Player";
        Object nothing = null; String none = null;
        int vowels = 0;
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            if (c == 'a' || c == 'e' || c == 'i' || c == 'o' || c == 'u') vowels++;
        }
        char next = (char) (s.charAt(0) + 1);
        return s.length() + " " + vowels + " " + next + " " + s.equals("메아리 Player") + " "
                + s.equals("메아리") + " " + s.hashCode() + " " + nothing + none + " " + 'c' + 1 + 2L + 3.0f
                + 4.0 + true + " " + "".isEmpty() + " " + ("a" + "b" == "ab") + " " + (char) 65;
    }

    // ---- 클래스 ----

    static abstract class Shape {
        static int created;
        final String name;
        Shape(String name) { this.name = name; created++; }
        abstract double area();
        String describe() { return name + "=" + area(); }
        @Override public String toString() { return "Shape(" + describe() + ")"; }
    }

    static class Rect extends Shape {
        final double w, h;
        Rect(double w, double h) { this("rect", w, h); }
        Rect(String name, double w, double h) { super(name); this.w = w; this.h = h; }
        @Override double area() { return w * h; }
    }

    static class Square extends Rect {
        Square(double side) { super("square", side, side); }
        @Override String describe() { return "[" + super.describe() + "]"; }
    }

    static class Circle extends Shape {
        final double r;
        Circle(double r) { super("circle"); this.r = r; }
        @Override double area() { return 3 * r * r; }
        @Override public boolean equals(Object other) { return other instanceof Circle && ((Circle) other).r == r; }
        @Override public int hashCode() { return (int) r; }
    }

    public static String inheritance() {
        Shape.created = 0;
        Shape[] shapes = {new Rect(2, 3), new Square(4), new Circle(1)};
        StringBuilder out = new StringBuilder();
        for (Shape shape : shapes) out.append(shape).append(' ');
        Object o = shapes[1];
        out.append(o instanceof Rect).append(o instanceof Square).append(o instanceof Circle)
                .append(o instanceof Shape).append(null instanceof Shape);
        out.append(' ').append(new Circle(2).equals(new Circle(2))).append(new Circle(2).equals(new Circle(3)))
                .append(new Circle(7).hashCode()).append(new Rect(1, 1).equals(new Rect(1, 1)));
        return out + " " + Shape.created + " " + o.getClass().getName();
    }

    interface Greeter {
        String name();
        default String greet() { return "안녕, " + name() + punctuation(); }
        default String punctuation() { return "!"; }
        static Greeter of(final String name) {
            return new Greeter() { public String name() { return name; } };
        }
    }

    interface Loud extends Greeter {
        @Override default String punctuation() { return "!!!"; }
    }

    static class Robot implements Loud {
        public String name() { return "로봇"; }
        @Override public String greet() { return Loud.super.greet() + " (삐빅)"; }
    }

    static class Person implements Greeter {
        public String name() { return "사람"; }
    }

    public static String interfaces() {
        Greeter[] all = {new Person(), new Robot(), Greeter.of("익명"), new Loud() { public String name() { return "큰소리"; } }};
        StringBuilder out = new StringBuilder();
        for (Greeter g : all) out.append(g.greet()).append('|');
        Object o = all[1];
        return out.toString() + (o instanceof Greeter) + (o instanceof Loud) + (all[0] instanceof Loud);
    }

    interface IntOp { int apply(int a, int b); }

    static int fold(int[] values, int start, IntOp op) {
        int result = start;
        for (int v : values) result = op.apply(result, v);
        return result;
    }

    public static String lambdas() {
        int[] values = {3, 1, 4, 1, 5, 9, 2, 6};
        final int bonus = 10;
        IntOp max = (a, b) -> a > b ? a : b;
        return fold(values, 0, (a, b) -> a + b) + " " + fold(values, 1, (a, b) -> a * b) + " "
                + fold(values, 0, max) + " " + fold(values, 0, (a, b) -> a + b + bonus) + " "
                + fold(values, 0, Cases::gcd);
    }

    class Counter {
        int count;
        void bump() { count++; total += count; }
    }

    int total;

    public static String innerClasses() {
        Cases outer = new Cases();
        Counter a = outer.new Counter(), b = outer.new Counter();
        a.bump(); a.bump(); b.bump();
        final int[] box = {0};
        Runnable0 r = new Runnable0() { public void run() { box[0] += outer.total; } };
        r.run(); r.run();
        return a.count + " " + b.count + " " + outer.total + " " + box[0];
    }

    interface Runnable0 { void run(); }

    static class Box<T> {
        private T value;
        Box(T value) { this.value = value; }
        T get() { return value; }
        <R> Box<R> with(R other) { return new Box<R>(other); }
    }

    public static String generics() {
        Box<String> text = new Box<String>("글");
        Box<int[]> numbers = text.with(new int[] {4, 5});
        return text.get() + text.get().length() + " " + numbers.get()[1];
    }

    // ---- static ----

    static class Constants {
        static final int I = 123456;
        static final long L = 9_000_000_000L;
        static final double D = 2.5;
        static final float F = 0.5f;
        static final String S = "상수";
        static final char C = '글';
        static final boolean Z = true;
        static final byte B = -5;
        static final short SH = -1234;
        static int counter = 7;
        static long big;
        static String text;
        static final int[] TABLE = {2, 4, 8};
        static final String LOG;
        static { LOG = "init:" + counter; counter *= 2; }
    }

    public static String statics() {
        Constants.counter++;
        Constants.big += Constants.L;
        return Constants.I + " " + Constants.L + " " + Constants.D + " " + Constants.F + " " + Constants.S
                + " " + Constants.C + " " + Constants.Z + " " + Constants.B + " " + Constants.SH + " "
                + Constants.LOG + " " + Constants.TABLE[2] + " " + Constants.text + " " + (Constants.big > 0);
    }

    static StringBuilder order = new StringBuilder();

    static class First { static int value = log("First", 1); }
    static class Second extends First { static int value = log("Second", First.value + 1); }
    static class Unused { static int value = log("Unused", 99); }
    static class Lazy { static int value = log("Lazy", 5); static int twice() { return value * 2; } }

    static int log(String name, int value) { order.append(name).append(';'); return value; }

    public static String initOrder() {
        order = new StringBuilder();
        order.append("start;");
        int second = Second.value;
        order.append("between;");
        int lazy = Lazy.twice();
        new First();
        return order.toString() + second + " " + lazy;
    }

    // ---- enum ----

    enum Color {
        RED("빨강", 1), GREEN("초록", 2), BLUE("파랑", 4);
        final String korean;
        final int bit;
        Color(String korean, int bit) { this.korean = korean; this.bit = bit; }
        Color next() { return values()[(ordinal() + 1) % values().length]; }
    }

    public static String enums() {
        StringBuilder out = new StringBuilder();
        int bits = 0;
        for (Color color : Color.values()) {
            out.append(color).append(color.ordinal()).append(color.korean);
            bits |= color.bit;
            switch (color) {
                case RED: out.append("(r)"); break;
                case BLUE: out.append("(b)"); break;
                default: out.append("(?)");
            }
        }
        Color c = Color.BLUE;
        return out + " " + bits + " " + c.next().name() + " " + (c == Color.BLUE) + " " + (c.next() == Color.RED)
                + " " + c.equals(Color.GREEN);
    }

    // ---- 예외 ----

    static class AppException extends Exception {
        final int code;
        AppException(String message, int code) { super(message); this.code = code; }
        AppException(String message, Throwable cause) { super(message, cause); this.code = -1; }
    }

    static int risky(int x) throws AppException {
        if (x < 0) throw new AppException("음수: " + x, x);
        if (x == 0) throw new IllegalArgumentException("영");
        return 100 / x;
    }

    public static String exceptions() {
        StringBuilder out = new StringBuilder();
        int[] inputs = {5, -3, 0};
        for (int input : inputs) {
            try {
                out.append(risky(input));
            } catch (AppException e) {
                out.append("app[").append(e.getMessage()).append(',').append(e.code).append(']');
            } catch (RuntimeException e) {
                out.append("rt[").append(e.getMessage()).append(']');
            } finally {
                out.append(';');
            }
        }
        try {
            try {
                risky(-1);
            } catch (AppException e) {
                throw new AppException("감쌈", e);
            }
        } catch (Exception e) {
            out.append(e.getMessage()).append('<').append(e.getCause().getMessage()).append(' ').append(e);
        }
        return out.toString();
    }

    static String name(Throwable t) { return t.getClass().getName(); }

    public static String vmExceptions() {
        StringBuilder out = new StringBuilder();
        int zero = 0; long lzero = 0;
        int[] array = new int[2]; int[] none = null; String noText = null; Object text = "글"; Object[] strings = new String[1];
        Cases nothing = null;
        try { out.append(1 / zero); } catch (ArithmeticException e) { out.append(name(e)).append(';'); }
        try { out.append(1 % zero); } catch (ArithmeticException e) { out.append("rem;"); }
        try { out.append(1L / lzero); } catch (ArithmeticException e) { out.append("ldiv;"); }
        try { out.append(1L % lzero); } catch (ArithmeticException e) { out.append("lrem;"); }
        try { out.append(array[2]); } catch (ArrayIndexOutOfBoundsException e) { out.append(name(e)).append(';'); }
        try { array[-1] = 1; } catch (IndexOutOfBoundsException e) { out.append("neg;"); }
        try { out.append(none[0]); } catch (NullPointerException e) { out.append(name(e)).append(';'); }
        try { out.append(none.length); } catch (NullPointerException e) { out.append("len;"); }
        try { out.append(noText.length()); } catch (NullPointerException e) { out.append("call;"); }
        try { out.append(nothing.total); } catch (NullPointerException e) { out.append("field;"); }
        try { nothing.total = 1; } catch (NullPointerException e) { out.append("put;"); }
        try { out.append((Cases) text); } catch (ClassCastException e) { out.append(name(e)).append(';'); }
        try { out.append(new int[zero - 1].length); } catch (NegativeArraySizeException e) { out.append(name(e)).append(';'); }
        try { strings[0] = new Object(); } catch (ArrayStoreException e) { out.append(name(e)).append(';'); }
        try { throw null; } catch (NullPointerException e) { out.append("thrownull;"); }
        try { synchronized (nothing) { out.append("no"); } } catch (NullPointerException e) { out.append("sync;"); }
        try { out.append("글".charAt(3)); } catch (StringIndexOutOfBoundsException e) { out.append(name(e)).append(';'); }
        try { out.append(forever(1)); } catch (StackOverflowError e) { out.append(name(e)).append(';'); }
        out.append((Object) null == (Cases) null).append(((Object) "s") instanceof String);
        return out.toString();
    }

    static int forever(int n) { return forever(n + 1) + 1; }

    /** 문자열 잇기(런타임이 직접 구현한 부품)를 거쳐 자기 자신을 끝없이 부른다. */
    static class Selfish {
        @Override public String toString() { return "<" + this + ">"; }
    }

    public static String recursionThroughRuntime() {
        try { return new Selfish().toString(); } catch (StackOverflowError e) { return name(e); }
    }

    @SuppressWarnings("finally")
    static int finallyWins() { try { return 1; } finally { return 2; } }

    static int finallyRuns(StringBuilder out) {
        int x = 1;
        try { return x; } finally { x = 5; out.append("f").append(x); }
    }

    public static String finallyOrder() {
        StringBuilder out = new StringBuilder();
        out.append(finallyWins()).append(finallyRuns(out)).append(' ');
        for (int i = 0; i < 4; i++) {
            try {
                if (i == 1) continue;
                if (i == 3) break;
                out.append('t').append(i);
            } finally {
                out.append('f').append(i);
            }
        }
        try {
            try { throw new IllegalStateException("안"); } finally { out.append(" 안쪽"); }
        } catch (IllegalStateException e) {
            out.append(" 바깥:").append(e.getMessage());
        }
        synchronized (out) { out.append(" 잠금"); }
        return out.toString();
    }

    static int depth(int n) throws AppException {
        if (n == 0) throw new AppException("바닥", 0);
        try { return depth(n - 1); } finally { unwound++; }
    }

    static int unwound;

    public static String unwinding() {
        unwound = 0;
        try { depth(50); return "없음"; } catch (AppException e) { return e.getMessage() + unwound; }
    }

    static class Broken {
        static int value = 1 / zero();
        static int zero() { return 0; }
    }

    public static String brokenInit() {
        String first, second;
        try { first = "" + Broken.value; } catch (ExceptionInInitializerError e) { first = name(e) + "<" + name(e.getCause()); }
        try { second = "" + Broken.value; } catch (NoClassDefFoundError e) { second = name(e); }
        return first + " " + second;
    }

    // ---- 값을 매개변수로 받는 연산들 ----
    // 위의 검사들은 값이 코드에 적혀 있어 컴파일러가 미리 계산해 버리기도 한다.
    // 여기서는 매개변수로 받아 실행 중에 계산하게 한다.

    public static String intOps() {
        return intOpsOf(0xF0F0A5C3, 1000, 7, 36) + " | " + intOpsOf(Integer.MIN_VALUE, -1, -3, 31)
                + " | " + intOpsOf(12345, 678, 5, -1) + " | " + intCompound(1000, 7, 3) + " | "
                + intCompound(-99999, -13, 33);
    }

    static String intOpsOf(int x, int y, int z, int n) {
        return (x + y) + " " + (x - y) + " " + (x * y) + " " + (x / y) + " " + (x % y) + " " + (x & y)
                + " " + (x | y) + " " + (x ^ y) + " " + (x << n) + " " + (x >> n) + " " + (x >>> n)
                + " " + (-x) + " " + (~x) + " " + (x / z) + " " + (x % z)
                + " " + (x + 100000) + " " + (10000 - x) + " " + (x * 300) + " " + (x / 300) + " "
                + (x % 300) + " " + (x & 0x3ff0) + " " + (x | 0x1000) + " " + (x ^ 0x5555)
                + " " + (x + 5) + " " + (5 - x) + " " + (x * 3) + " " + (x / 7) + " " + (x % 7) + " "
                + (x & 0x70) + " " + (x | 0x41) + " " + (x ^ 0x33) + " " + (x << 3) + " " + (x >> 3)
                + " " + (x >>> 3);
    }

    static int intCompound(int a, int b, int n) {
        a += b; a -= n; a *= b; a /= n; a %= 1000003; a &= ~b; a |= n; a ^= b;
        a <<= n; a >>= n; a >>>= n; a = -a; a = ~a;
        return a;
    }

    public static String longOps() {
        return longOpsOf(0xF0F0A5C3DEADBEEFL, 123456789L, 68) + " | " + longOpsOf(Long.MIN_VALUE, -1L, 63)
                + " | " + longOpsOf(987654321987L, -977L, 1) + " | " + longCompound(5_000_000_000L, 37L, 5);
    }

    static String longOpsOf(long x, long y, int n) {
        return (x + y) + " " + (x - y) + " " + (x * y) + " " + (x / y) + " " + (x % y) + " " + (x & y)
                + " " + (x | y) + " " + (x ^ y) + " " + (x << n) + " " + (x >> n) + " " + (x >>> n)
                + " " + (-x) + " " + (~x) + " " + (x > y) + (x < y) + (x == y) + " " + (x + 1)
                + " " + (x * 4294967296L) + " " + (x - 70000L);
    }

    static long longCompound(long a, long b, int n) {
        a += b; a -= n; a *= b; a /= n; a %= 1_000_000_007L; a &= ~b; a |= n; a ^= b;
        a <<= n; a >>= n; a >>>= n; a = -a; a = ~a;
        return a;
    }

    public static String realOps() {
        return floatOpsOf(7.5f, 2.25f) + " | " + floatOpsOf(-1e30f, 3e10f) + " | " + floatOpsOf(0f, 0f)
                + " | " + doubleOpsOf(7.5, 2.25) + " | " + doubleOpsOf(-1e300, 3e100) + " | "
                + doubleOpsOf(0.0, 0.0);
    }

    static String floatOpsOf(float a, float b) {
        float c = a;
        c += b; c -= 1.5f; c *= b; c /= 3f; c %= 7f;
        return (a + b) + " " + (a - b) + " " + (a * b) + " " + (a / b) + " " + (a % b) + " " + (-a)
                + " " + (a < b) + (a > b) + (a <= b) + (a >= b) + (a == b) + (a != b) + " " + c;
    }

    static String doubleOpsOf(double a, double b) {
        double c = a;
        c += b; c -= 1.5; c *= b; c /= 3; c %= 7;
        return (a + b) + " " + (a - b) + " " + (a * b) + " " + (a / b) + " " + (a % b) + " " + (-a)
                + " " + (a < b) + (a > b) + (a <= b) + (a >= b) + (a == b) + (a != b) + " " + c;
    }

    public static String convertOps() {
        return convertOf(123456789, 1234567890123456789L, 3.99f, -3.99)
                + " | " + convertOf(-200, -40000L, 1e20f, 1e300)
                + " | " + convertOf(0x12345678, Long.MIN_VALUE, -1e20f, -1e300)
                + " | " + convertOf(65, 66L, 0f / zeroF(), 0.0 / zeroF());
    }

    static float zeroF() { return 0f; }

    static String convertOf(int i, long l, float f, double d) {
        return (long) i + " " + (float) i + " " + (double) i + " " + (int) l + " " + (float) l + " "
                + (double) l + " " + (int) f + " " + (long) f + " " + (double) f + " " + (int) d + " "
                + (long) d + " " + (float) d + " " + (byte) i + " " + (int) (char) i + " " + (short) i
                + " " + (byte) l + " " + (short) f + " " + (int) (char) d;
    }

    // ---- 작은 타입의 필드 ----

    static class Smalls {
        boolean z; byte b; char c; short s; float f; double d; long l;
        static boolean sz; static byte sb; static char sc; static short ss; static float sf; static double sd;
    }

    public static String smallFields() {
        return smallFieldsOf(new Smalls(), 200, true) + " " + smallFieldsOf(new Smalls(), -70000, false);
    }

    static String smallFieldsOf(Smalls o, int v, boolean flag) {
        o.z = flag; o.b = (byte) v; o.c = (char) v; o.s = (short) v; o.f = v / 8f; o.d = v / 8.0; o.l = v * 100000L;
        Smalls.sz = !flag; Smalls.sb = (byte) (v + 1); Smalls.sc = (char) (v + 1); Smalls.ss = (short) (v + 1);
        Smalls.sf = o.f * 2; Smalls.sd = o.d * 2;
        o.b++; o.c++; o.s--; o.l++;
        return o.z + "," + o.b + "," + (int) o.c + "," + o.s + "," + o.f + "," + o.d + "," + o.l + ","
                + Smalls.sz + "," + Smalls.sb + "," + (int) Smalls.sc + "," + Smalls.ss + "," + Smalls.sf
                + "," + Smalls.sd;
    }

    // ---- 레지스터를 많이 쓰는 코드 ----

    interface Wide {
        long wide(int a, long b, int c, long d, int e, long f, String g);
    }

    static class WideBase implements Wide {
        public long wide(int a, long b, int c, long d, int e, long f, String g) {
            return a + b * 2 + c * 3 + d * 4 + e * 5 + f * 6 + g.length();
        }
    }

    static class WideChild extends WideBase {
        @Override public long wide(int a, long b, int c, long d, int e, long f, String g) {
            return super.wide(a, b, c, d, e, f, g) + 1000;
        }
    }

    static int many(int a, int b, int c, int d, int e, int f, int g, int h, int i, int j, int k, int l,
            int m, int n, int o, int p, int q, int r) {
        return a - b + c - d + e - f + g - h + i - j + k - l + m - n + o - p + q * r;
    }

    public static String manyRegisters() {
        return manyOf(3, 1_000_000_007L, "글자", new WideChild(), new WideBase());
    }

    static String manyOf(int seed, long big, String text, WideBase child, Wide base) {
        int a = seed + 1, b = a * 2, c = b + 3, d = c * 4, e = d - 5, f = e * 6, g = f + 7, h = g - 8;
        int i = h * 9, j = i + 10, k = j - 11, l = k + 12, m = l * 2, n = m - 14, o = n + 15, p = o - 16;
        int q = p + 17, r = q % 18;
        long la = big + a, lb = la * b, lc = lb - c, ld = lc ^ d, le = ld + e, lf = le - f, lg = lf + g, lh = lg * h;
        String sa = text + a, sb = sa + b, sc = sb + c, sd = sc + d;
        double da = seed / 4.0, db = da * a, dc = db + b, dd = dc - c;
        int all = many(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r);
        long w1 = child.wide(a, la, b, lb, c, lc, sd);
        long w2 = base.wide(r, lh, q, lg, p, lf, sa);
        return all + " " + w1 + " " + w2 + " " + (la + lb + lc + ld + le + lf + lg + lh) + " " + sd + sc.length()
                + sb.length() + " " + (da + db + dc + dd) + " " + (a + b + c + d + e + f + g + h + i + j + k + l + m + n + o + p + q + r);
    }

    public static String longLoop() {
        return longLoopOf(40, 3);
    }

    /** 몸통이 큰 반복문: 먼 거리의 분기가 나온다. */
    static String longLoopOf(int rounds, int seed) {
        int a = seed, b = 1, c = 2;
        long total = 0;
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < rounds; i++) {
            a = a * 31 + i; b = b * 17 + a; c = c * 13 + b;
            if ((a & 1) == 0) { a ^= b; total += a; } else { a += c; total -= a; }
            if ((b & 2) == 0) { b ^= c; total += b; } else { b += a; total -= b; }
            if ((c & 4) == 0) { c ^= a; total += c; } else { c += b; total -= c; }
            switch (i % 5) {
                case 0: total += a % 1000; break;
                case 1: total -= b % 1000; break;
                case 2: total ^= c; break;
                case 3: total <<= 1; break;
                default: total >>= 1;
            }
            if (i % 10 == 9) out.append(total % 100000).append(',');
            a = a * 31 + i; b = b * 17 + a; c = c * 13 + b;
            if ((a & 8) == 0) { a ^= b; total += a; } else { a += c; total -= a; }
            if ((b & 16) == 0) { b ^= c; total += b; } else { b += a; total -= b; }
            if ((c & 32) == 0) { c ^= a; total += c; } else { c += b; total -= c; }
        }
        return out.toString() + a + " " + b + " " + c + " " + total;
    }
}
