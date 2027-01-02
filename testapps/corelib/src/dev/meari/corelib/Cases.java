package dev.meari.corelib;

import java.io.BufferedInputStream;
import java.io.BufferedOutputStream;
import java.io.BufferedReader;
import java.io.BufferedWriter;
import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.CharArrayWriter;
import java.io.DataInputStream;
import java.io.DataOutputStream;
import java.io.EOFException;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.FileReader;
import java.io.FileWriter;
import java.io.IOException;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.PrintStream;
import java.io.PrintWriter;
import java.io.Reader;
import java.io.StringReader;
import java.io.StringWriter;
import java.io.UnsupportedEncodingException;
import java.io.Writer;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Comparator;
import java.util.HashMap;
import java.util.Enumeration;
import java.util.HashSet;
import java.util.Hashtable;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.LinkedList;
import java.util.List;
import java.util.Map;
import java.util.NoSuchElementException;
import java.util.Stack;
import java.util.Timer;
import java.util.TimerTask;
import java.util.TreeMap;
import java.util.TreeSet;
import java.util.Vector;

/**
 * 자바 기본 부품(숫자, 컬렉션, 문자열) 검사. 검사 하나는 인자 없는 public static
 * 메서드이고 결과를 문자열로 돌려준다. 진짜 자바에서 돌린 결과와 비교한다.
 *
 * HashMap·HashSet은 꺼내는 순서가 자바 구현마다 다르므로 순서에 기대지 않게 쓴다.
 */
public class Cases {
    // 컴파일러가 미리 계산하지 못하게 값을 숨긴다.
    static int hide(int value) { return value; }
    static String hide(String value) { return value; }

    public static String integerBasics() {
        Integer a = hide(127), b = hide(127), c = hide(1000);
        return a.equals(b) + " " + (a == b) + " " + c.hashCode() + " " + a.compareTo(c) + " "
                + Integer.valueOf(hide(-5)).intValue() + " " + c.longValue() + " " + c.doubleValue()
                + " " + Integer.MAX_VALUE + " " + Integer.MIN_VALUE;
    }

    public static String integerText() {
        return Integer.toString(hide(-12345)) + " " + Integer.toString(hide(255), 16) + " "
                + Integer.toHexString(hide(-1)) + " " + Integer.toBinaryString(hide(10)) + " "
                + Integer.toOctalString(hide(64)) + " " + Integer.toString(Integer.MIN_VALUE) + " "
                + Integer.valueOf(hide(42)) + " " + String.valueOf(hide(7));
    }

    public static String integerParse() {
        StringBuilder out = new StringBuilder();
        out.append(Integer.parseInt(hide("123"))).append(' ');
        out.append(Integer.parseInt(hide("-2147483648"))).append(' ');
        out.append(Integer.parseInt(hide("ff"), 16)).append(' ');
        out.append(Integer.valueOf(hide("+77"))).append(' ');
        for (String bad : new String[] {"", "12a", "2147483648", "-"}) {
            try {
                Integer.parseInt(hide(bad));
                out.append("ok ");
            } catch (NumberFormatException e) {
                out.append("NFE ");
            }
        }
        return out.toString().trim();
    }

    public static String integerBits() {
        int x = hide(0x00F0F000);
        return Integer.bitCount(x) + " " + Integer.highestOneBit(x) + " " + Integer.lowestOneBit(x)
                + " " + Integer.numberOfLeadingZeros(x) + " " + Integer.numberOfTrailingZeros(x)
                + " " + Integer.reverse(x) + " " + Integer.reverseBytes(x) + " "
                + Integer.rotateLeft(x, 12) + " " + Integer.signum(hide(-9));
    }

    public static String longBasics() {
        Long big = Long.valueOf(hide(3) * 4000000000L);
        return big + " " + big.hashCode() + " " + Long.parseLong(hide("-9223372036854775808")) + " "
                + Long.toHexString(big) + " " + Long.toString(big, 36) + " " + Long.bitCount(big)
                + " " + Long.numberOfTrailingZeros(big) + " " + big.equals(12000000000L) + " "
                + Long.MAX_VALUE + " " + Long.signum(-big);
    }

    public static String smallNumbers() {
        Short s = (short) hide(-300);
        Byte b = (byte) hide(200);
        return s + " " + b + " " + Short.parseShort(hide("32767")) + " " + Byte.parseByte(hide("-128"))
                + " " + s.hashCode() + " " + b.intValue() + " " + Short.MAX_VALUE + " " + Byte.MIN_VALUE;
    }

    public static String booleans() {
        Boolean t = hide(1) == 1;
        return t + " " + Boolean.parseBoolean(hide("TRUE")) + " " + Boolean.parseBoolean(hide("yes"))
                + " " + Boolean.valueOf(hide("false")) + " " + t.hashCode() + " "
                + Boolean.FALSE.hashCode() + " " + t.equals(Boolean.TRUE) + " " + Boolean.toString(false);
    }

    public static String characters() {
        char c = (char) hide('a');
        return Character.isDigit((char) hide('7')) + " " + Character.isLetter(c) + " "
                + Character.isLetterOrDigit((char) hide('_')) + " " + Character.isUpperCase(c) + " "
                + Character.toUpperCase(c) + " " + Character.toLowerCase((char) hide('Q')) + " "
                + Character.isWhitespace((char) hide('\t')) + " " + Character.digit((char) hide('f'), 16)
                + " " + Character.forDigit(hide(11), 16) + " " + Character.valueOf(c) + " "
                + Character.getNumericValue((char) hide('8')) + " " + (int) Character.MAX_VALUE + " "
                + Character.isLetter((char) hide('한')) + " " + Character.toChars(hide(0x1F600)).length;
    }

    public static String doubles() {
        Double d = hide(3) / 4.0;
        return d + " " + d.intValue() + " " + Double.valueOf(hide("2.5e3")) + " "
                + Double.parseDouble(hide(" -0.125 ")) + " " + Double.isNaN(0.0 / hide(0)) + " "
                + Double.isInfinite(1.0 / hide(0)) + " " + Double.compare(0.0, -0.0) + " "
                + d.equals(0.75) + " " + d.hashCode() + " " + Double.doubleToLongBits(d) + " "
                + Double.longBitsToDouble(0x4059000000000000L) + " " + Double.MAX_VALUE + " "
                + Double.toString(1.0e-5) + " " + Double.toString(100.0) + " " + Double.MIN_VALUE;
    }

    public static String floats() {
        Float f = hide(1) / 3.0f;
        String bad;
        try {
            bad = "" + Float.parseFloat(hide("abc"));
        } catch (NumberFormatException e) {
            bad = "NFE";
        }
        return f + " " + Float.parseFloat(hide("1.5")) + " " + Float.floatToIntBits(f) + " "
                + Float.intBitsToFloat(0x40490fdb) + " " + f.hashCode() + " " + Float.compare(f, 0.5f)
                + " " + Float.isNaN(Float.NaN) + " " + Float.MAX_VALUE + " " + f.doubleValue() + " " + bad;
    }

    public static String math() {
        int n = hide(-7);
        double x = hide(2);
        return Math.abs(n) + " " + Math.max(n, 3) + " " + Math.min(n, 3L) + " " + Math.sqrt(x) + " "
                + Math.pow(x, 10) + " " + Math.floor(-x / 3) + " " + Math.ceil(x / 3) + " "
                + Math.round(2.5) + " " + Math.round(-2.5) + " " + Math.round(1.4f) + " "
                + Math.rint(2.5) + " " + Math.signum(-x) + " " + Math.abs(-0.0) + " "
                + Math.hypot(3, 4) + " " + Math.cbrt(27) + " " + Math.toDegrees(Math.PI) + " "
                + Math.floor(Math.sin(x) * 1e6) + " " + Math.floor(Math.log(x) * 1e6) + " "
                + Math.floor(Math.exp(x) * 1e6) + " " + Math.floor(Math.atan2(1, x) * 1e6);
    }

    public static String boxing() {
        Object[] things = {hide(1), 2L, 3.0f, 4.0, 'c', true, (short) 5, (byte) 6};
        StringBuilder out = new StringBuilder();
        for (Object thing : things) {
            out.append(thing.getClass().getName().substring(10)).append('=').append(thing).append(' ');
        }
        int sum = 0;
        List<Integer> numbers = new ArrayList<Integer>();
        for (int i = 0; i < 5; i++) numbers.add(i * i);
        for (int number : numbers) sum += number;
        Number number = hide(9);
        return out.toString() + sum + " " + (number instanceof Integer) + " " + number.floatValue();
    }

    public static String arrayList() {
        ArrayList<String> list = new ArrayList<String>();
        for (int i = 0; i < 20; i++) list.add("v" + i);
        list.remove(3);
        list.remove("v7");
        list.add(0, "first");
        list.set(1, "second");
        String text = list.size() + " " + list.get(0) + " " + list.get(5) + " " + list.indexOf("v10")
                + " " + list.contains("v7") + " " + list.subList(2, 5) + " " + list.isEmpty();
        try {
            list.get(99);
        } catch (IndexOutOfBoundsException e) {
            text += " IOOBE";
        }
        list.clear();
        return text + " " + list + " " + list.size();
    }

    public static String arrayListIteration() {
        List<Integer> list = new ArrayList<Integer>(Arrays.asList(5, 3, 8, 1, 9, 2));
        Iterator<Integer> it = list.iterator();
        while (it.hasNext()) {
            if (it.next() % 2 == 1) it.remove();
        }
        String text = list.toString();
        try {
            for (Integer value : list) {
                if (value == 8) list.add(100);
            }
        } catch (java.util.ConcurrentModificationException e) {
            text += " CME";
        }
        Object[] copy = list.toArray();
        Integer[] typed = list.toArray(new Integer[0]);
        return text + " " + copy.length + " " + typed[0] + " " + list.equals(Arrays.asList(8, 2, 100))
                + " " + list.hashCode();
    }

    public static String hashMap() {
        HashMap<String, Integer> map = new HashMap<String, Integer>();
        for (int i = 0; i < 100; i++) map.put("key" + i, i);
        map.put("key5", 500);
        map.remove("key6");
        map.put(null, -1);
        int sum = 0;
        for (Map.Entry<String, Integer> entry : map.entrySet()) sum += entry.getValue();
        int keys = 0;
        for (String key : map.keySet()) keys += key == null ? 1000 : key.length();
        return map.size() + " " + map.get("key5") + " " + map.get("key6") + " " + map.get(null) + " "
                + map.containsKey("key99") + " " + map.containsValue(77) + " " + sum + " " + keys
                + " " + map.values().size() + " " + new HashMap<String, Integer>().isEmpty();
    }

    public static String hashMapWithObjects() {
        Map<Integer, List<String>> groups = new HashMap<Integer, List<String>>();
        for (String word : new String[] {"a", "bb", "cc", "d", "eee", "ff"}) {
            List<String> group = groups.get(word.length());
            if (group == null) {
                group = new ArrayList<String>();
                groups.put(word.length(), group);
            }
            group.add(word);
        }
        Map<Long, Character> other = new HashMap<Long, Character>();
        other.put(1L << 40, 'x');
        return groups.get(1) + " " + groups.get(2) + " " + groups.get(3) + " " + groups.get(4) + " "
                + other.get(1L << 40) + " " + other.get(1L) + " " + groups.equals(new HashMap<Integer, List<String>>(groups));
    }

    public static String linkedHashMap() {
        LinkedHashMap<String, Integer> map = new LinkedHashMap<String, Integer>();
        map.put("하나", 1);
        map.put("둘", 2);
        map.put("셋", 3);
        map.put("하나", 10);
        map.remove("둘");
        map.put("넷", 4);
        return map + " " + map.keySet() + " " + map.values();
    }

    public static String sets() {
        HashSet<Integer> set = new HashSet<Integer>();
        for (int i = 0; i < 50; i++) set.add(i % 10);
        boolean added = set.add(3);
        TreeSet<Integer> sorted = new TreeSet<Integer>(set);
        sorted.add(-4);
        sorted.remove(5);
        java.util.LinkedHashSet<String> ordered = new java.util.LinkedHashSet<String>(Arrays.asList("c", "a", "c", "b"));
        return set.size() + " " + added + " " + set.contains(9) + " " + sorted + " " + sorted.first()
                + " " + sorted.last() + " " + sorted.headSet(3) + " " + sorted.ceiling(5) + " " + ordered;
    }

    public static String treeMap() {
        TreeMap<String, Integer> map = new TreeMap<String, Integer>();
        for (String word : new String[] {"pear", "apple", "fig", "kiwi", "banana"}) {
            map.put(word, word.length());
        }
        map.remove("fig");
        TreeMap<Integer, String> reversed = new TreeMap<Integer, String>(Collections.reverseOrder());
        for (int i = 0; i < 5; i++) reversed.put(i, "v" + i);
        return map + " " + map.firstKey() + " " + map.lastEntry().getValue() + " "
                + map.headMap("kiwi") + " " + map.floorKey("c") + " " + reversed.keySet() + " "
                + map.descendingMap();
    }

    public static String linkedListAndDeque() {
        LinkedList<Integer> list = new LinkedList<Integer>();
        for (int i = 0; i < 5; i++) list.add(i);
        list.addFirst(-1);
        list.removeLast();
        list.add(2, 99);
        ArrayDeque<String> deque = new ArrayDeque<String>();
        deque.push("a");
        deque.push("b");
        deque.addLast("c");
        String popped = deque.pop();
        String text = list + " " + list.getFirst() + " " + list.peekLast() + " " + popped + " "
                + deque.peekFirst() + " " + deque.pollLast() + " " + deque.size();
        try {
            new LinkedList<String>().getFirst();
        } catch (NoSuchElementException e) {
            text += " NSEE";
        }
        return text;
    }

    public static String sorting() {
        int[] numbers = new int[200];
        int seed = hide(12345);
        for (int i = 0; i < numbers.length; i++) {
            seed = seed * 1103515245 + 12345;
            numbers[i] = (seed >>> 16) % 1000;
        }
        Arrays.sort(numbers);
        boolean sorted = true;
        for (int i = 1; i < numbers.length; i++) sorted &= numbers[i - 1] <= numbers[i];
        String[] words = {"delta", "Alpha", "charlie", "bravo", "echo"};
        Arrays.sort(words);
        String byOrder = Arrays.toString(words);
        Arrays.sort(words, new Comparator<String>() {
            public int compare(String a, String b) {
                return a.length() != b.length() ? a.length() - b.length() : a.compareToIgnoreCase(b);
            }
        });
        List<Double> reals = new ArrayList<Double>(Arrays.asList(2.5, -1.0, 9.75, 0.0));
        Collections.sort(reals);
        long[] longs = {5L, -3L, 1L << 40, 0L};
        Arrays.sort(longs);
        return sorted + " " + numbers[0] + " " + numbers[199] + " " + Arrays.binarySearch(numbers, numbers[50])
                / 1000 + " " + byOrder + " " + Arrays.toString(words) + " " + reals + " "
                + Arrays.toString(longs);
    }

    public static String arraysHelpers() {
        int[] filled = new int[5];
        Arrays.fill(filled, 7);
        int[] longer = Arrays.copyOf(filled, 7);
        String[] part = Arrays.copyOfRange(new String[] {"a", "b", "c", "d"}, 1, 3);
        char[] chars = {'m', 'e', 'a', 'r', 'i'};
        return Arrays.toString(longer) + " " + Arrays.toString(part) + " "
                + Arrays.equals(filled, new int[] {7, 7, 7, 7, 7}) + " " + Arrays.hashCode(filled) + " "
                + Arrays.asList(1, 2, 3).contains(2) + " " + Arrays.toString(chars) + " "
                + Arrays.deepToString(new int[][] {{1, 2}, {3}}) + " " + new String(chars, 1, 3);
    }

    public static String collectionsHelpers() {
        List<Integer> list = new ArrayList<Integer>(Arrays.asList(4, 1, 3, 2));
        Collections.reverse(list);
        String reversed = list.toString();
        Collections.swap(list, 0, 3);
        List<Integer> fixed = Collections.unmodifiableList(list);
        String text = reversed + " " + list + " " + Collections.max(list) + " " + Collections.min(list)
                + " " + Collections.emptyList().size() + " " + Collections.singletonList("x") + " "
                + Collections.nCopies(3, "ab") + " " + Collections.frequency(list, 3);
        try {
            fixed.add(5);
        } catch (UnsupportedOperationException e) {
            text += " UOE";
        }
        return text;
    }

    public static String arrayCopy() {
        int[] numbers = {1, 2, 3, 4, 5, 6};
        System.arraycopy(numbers, 0, numbers, 2, 4);
        Object[] objects = {"a", "b", "c"};
        String[] strings = new String[3];
        System.arraycopy(objects, 0, strings, 0, 3);
        String text = Arrays.toString(numbers) + " " + Arrays.toString(strings);
        try {
            System.arraycopy(numbers, 4, numbers, 0, 5);
        } catch (IndexOutOfBoundsException e) {
            text += " IOOBE";
        }
        try {
            System.arraycopy(new Object[] {1}, 0, strings, 0, 1);
        } catch (ArrayStoreException e) {
            text += " ASE";
        }
        return text;
    }

    public static String stringMethods() {
        String s = hide("  Hello, Meari World  ");
        String t = s.trim();
        return t.substring(7) + "|" + t.substring(0, 5) + "|" + t.indexOf("Meari") + "|" + t.indexOf('o')
                + "|" + t.lastIndexOf('o') + "|" + t.indexOf("xyz") + "|" + t.contains("World") + "|"
                + t.startsWith("Hello") + "|" + t.endsWith("d") + "|" + t.toUpperCase() + "|"
                + t.toLowerCase() + "|" + t.replace('l', 'L') + "|" + t.replace("Meari", "메아리") + "|"
                + t.compareTo("Hello") + "|" + "abc".compareTo("abd") + "|" + t.equalsIgnoreCase("HELLO, MEARI WORLD")
                + "|" + t.concat("!") + "|" + new String(t.toCharArray(), 0, 4) + "|" + s.length() + "|"
                + "".isEmpty() + "|" + String.valueOf(1.5) + String.valueOf('c') + String.valueOf(true)
                + String.valueOf(99L);
    }

    public static String stringBuilderMethods() {
        StringBuilder b = new StringBuilder(hide("abcdef"));
        b.insert(0, "<").append('>').reverse();
        String first = b.toString();
        b.setLength(3);
        b.setCharAt(0, 'X');
        b.deleteCharAt(1).append(1.5f).append(2.0).append(3L).append((Object) null);
        b.delete(0, 1).insert(2, 42);
        return first + " " + b + " " + b.length() + " " + b.charAt(0) + " " + b.indexOf("null") + " "
                + b.substring(2, 5);
    }

    public static String stringKeys() {
        Map<String, String> map = new HashMap<String, String>();
        map.put(hide("a") + hide("b"), "joined");
        String built = new StringBuilder().append('a').append('b').toString();
        return map.get("ab") + " " + map.get(built) + " " + "ab".hashCode() + " " + (built.intern() == "ab")
                + " " + "메아리".hashCode();
    }

    public static String split() {
        String csv = hide("a,b,,c,,");
        return Arrays.toString(csv.split(",")) + " " + Arrays.toString(csv.split(",", -1)) + " "
                + Arrays.toString(csv.split(",", 2)) + " " + Arrays.toString(hide("one two  three").split(" "))
                + " " + Arrays.toString(hide("1.2.3").split("\\.")) + " " + Arrays.toString(hide("a|b").split("\\|"))
                + " " + Arrays.toString(hide("없음").split(",")) + " " + hide("").split(",").length + " "
                + Arrays.toString(hide("k=v=w").split("=", 2));
    }

    public static String format() {
        int n = hide(42);
        return String.format("%d|%5d|%-5d|%05d|%,d|%+d|% d|%(d", n, n, n, n, 1234567, n, n, -n) + " "
                + String.format("%x %X %o %#x %08x %x", 255, 255, 8, 255, 255, -1) + " "
                + String.format("%s|%10s|%-10s|%.2s|%S", "abc", "abc", "abc", "abc", "abc") + " "
                + String.format("%c%c %b %b %b", 'x', 65, true, null, "s") + " "
                + String.format("%d %d %d %x", 5L, (short) 6, (byte) 7, (byte) -1) + " "
                + String.format("%2$s-%1$s-%<s %s %%%n", "a", "b").trim() + " "
                + String.format("%s %s %s", null, 1.5, new int[0].length);
    }

    public static String formatReals() {
        double x = hide(1) * 1234.5678;
        return String.format("%f|%.2f|%10.3f|%-10.1f|%010.2f|%,.2f|%+.1f", x, x, x, x, x, x * 1000, x) + " "
                + String.format("%.0f %.0f %.0f %.1f %.2f %.3f", 0.5, 1.5, 2.5, 0.15, 0.125, 1e-7) + " "
                + String.format("%e %.2e %E %.0e", x, 0.000123456, x, 5.0) + " "
                + String.format("%f %.1f %f %f", 1.0f / 3, -0.0, Double.NaN, Double.NEGATIVE_INFINITY) + " "
                + String.format("%.2f%%", 99.5) + " " + String.format("%6.2f|%(.1f", -1.005, -2.5);
    }

    public static String formatErrors() {
        StringBuilder out = new StringBuilder();
        String[] patterns = {"%d %d", "%q", "%d", "%c", "%.2f"};
        Object[][] args = {{1}, {1}, {"text"}, {"text"}, {3}};
        for (int i = 0; i < patterns.length; i++) {
            try {
                out.append(String.format(patterns[i], args[i]));
            } catch (RuntimeException e) {
                out.append(e.getClass().getName().substring(10));
            }
            out.append(' ');
        }
        return out.toString().trim();
    }

    public static String stringBytes() throws UnsupportedEncodingException {
        String text = hide("메아리 abc é");
        byte[] utf8 = text.getBytes("UTF-8");
        byte[] latin = text.getBytes("ISO-8859-1");
        String unsupported;
        try {
            text.getBytes("x-no-such-charset");
            unsupported = "ok";
        } catch (UnsupportedEncodingException e) {
            unsupported = "UEE";
        }
        return utf8.length + " " + Arrays.toString(Arrays.copyOf(utf8, 4)) + " " + new String(utf8, "UTF-8")
                + " " + new String(latin, "ISO-8859-1") + " " + new String(utf8, 10, 3, "UTF-8") + " "
                + text.getBytes("US-ASCII").length + " " + new String(new byte[] {72, 105}) + " "
                + unsupported + " " + (int) new String(new byte[] {(byte) 0xff}, "UTF-8").charAt(0);
    }

    public static String moreStringMethods() {
        String s = hide("Hello, World");
        StringBuffer buffer = new StringBuffer("ab");
        buffer.append(1).append('c').append("d").insert(0, "<").reverse();
        return s.lastIndexOf('o', 5) + " " + s.lastIndexOf("o", 7) + " " + s.regionMatches(7, "World!", 0, 5)
                + " " + s.regionMatches(true, 0, "HELLO", 0, 5) + " " + s.codePointAt(1) + " "
                + s.contentEquals(new StringBuilder("Hello, World")) + " " + String.valueOf(s.toCharArray(), 7, 5)
                + " " + buffer + " " + buffer.length() + " " + "b".compareToIgnoreCase("A");
    }

    public static String byteStreams() throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        BufferedOutputStream out = new BufferedOutputStream(bytes, 4);
        for (int i = 0; i < 10; i++) out.write(i * 30);
        out.write(new byte[] {1, 2, 3, 4, 5, 6}, 1, 4);
        int before = bytes.size();
        out.flush();
        byte[] data = bytes.toByteArray();
        InputStream in = new BufferedInputStream(new ByteArrayInputStream(data), 3);
        int first = in.read();
        in.mark(10);
        byte[] chunk = new byte[5];
        int got = in.read(chunk);
        in.reset();
        // skip은 요청보다 적게 건너뛸 수 있고 그 양은 구현마다 다르므로 작은 값만 쓴다.
        long skipped = in.skip(2);
        return before + " " + data.length + " " + Arrays.toString(data) + " " + first + " " + got + " "
                + Arrays.toString(chunk) + " " + skipped + " " + in.read() + " " + in.available();
    }

    public static String dataStreams() throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        DataOutputStream out = new DataOutputStream(bytes);
        out.writeInt(hide(0x12345678));
        out.writeLong(-2L);
        out.writeDouble(3.25);
        out.writeFloat(-1.5f);
        out.writeShort(-300);
        out.writeBoolean(true);
        out.writeByte(200);
        out.writeChar('한');
        out.writeUTF("메아리 UTF");
        DataInputStream in = new DataInputStream(new ByteArrayInputStream(bytes.toByteArray()));
        String text = out.size() + " " + Integer.toHexString(in.readInt()) + " " + in.readLong() + " "
                + in.readDouble() + " " + in.readFloat() + " " + in.readShort() + " " + in.readBoolean()
                + " " + in.readUnsignedByte() + " " + in.readChar() + " " + in.readUTF();
        try {
            in.readInt();
        } catch (EOFException e) {
            text += " EOF";
        }
        return text;
    }

    public static String readersAndWriters() throws IOException {
        StringWriter text = new StringWriter();
        PrintWriter printer = new PrintWriter(text);
        printer.println("첫 줄");
        printer.print(42);
        printer.print(' ');
        printer.println(1.5);
        printer.printf("%d+%d=%d%n", 1, 2, 3);
        printer.flush();
        BufferedWriter writer = new BufferedWriter(text, 8);
        writer.write("끝에서 둘째");
        writer.newLine();
        writer.write("마지막 (줄바꿈 없음)");
        writer.close();
        BufferedReader reader = new BufferedReader(new StringReader(text.toString()), 4);
        StringBuilder out = new StringBuilder();
        String line;
        int lines = 0;
        while ((line = reader.readLine()) != null) {
            out.append('[').append(line).append(']');
            lines++;
        }
        CharArrayWriter chars = new CharArrayWriter();
        chars.write("abc");
        chars.append('d').append("ef", 0, 1);
        return lines + " " + out + " " + chars + " " + chars.size() + " " + reader.read();
    }

    public static String textEncoding() throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        Writer writer = new OutputStreamWriter(bytes, "UTF-8");
        writer.write("메아리 😀 é\n둘째 줄");
        writer.close();
        byte[] data = bytes.toByteArray();
        BufferedReader reader = new BufferedReader(new InputStreamReader(new ByteArrayInputStream(data), "UTF-8"));
        String first = reader.readLine();
        String second = reader.readLine();
        ByteArrayOutputStream latin = new ByteArrayOutputStream();
        Writer latinWriter = new OutputStreamWriter(latin, "ISO-8859-1");
        latinWriter.write("é한");
        latinWriter.flush();
        Reader broken = new InputStreamReader(new ByteArrayInputStream(new byte[] {'a', (byte) 0xff, 'b', (byte) 0xe3, (byte) 0x81}));
        StringBuilder codes = new StringBuilder();
        for (int c; (c = broken.read()) != -1; ) codes.append(Integer.toHexString(c)).append(',');
        String unsupported;
        try {
            new InputStreamReader(new ByteArrayInputStream(data), "x-no-such-charset");
            unsupported = "ok";
        } catch (UnsupportedEncodingException e) {
            unsupported = "UEE";
        }
        return data.length + " " + first + "|" + second + "|" + first.length() + " "
                + Arrays.toString(latin.toByteArray()) + " " + codes + " " + unsupported + " " + reader.readLine();
    }

    public static String printStream() throws IOException {
        ByteArrayOutputStream bytes = new ByteArrayOutputStream();
        PrintStream out = new PrintStream(bytes);
        out.println("안녕");
        out.print(7);
        out.print('x');
        out.print(true);
        out.println(2.5);
        out.printf("%s=%05.1f%n", "pi", 3.14159);
        out.println(new int[] {1}.length);
        out.println((Object) null);
        out.write(65);
        out.flush();
        return new String(bytes.toByteArray(), "UTF-8").replace("\n", "/") + " " + out.checkError();
    }

    /** 검사용 빈 폴더. 임시 폴더(java.io.tmpdir) 안에 만든다. */
    static File workDir(String name) {
        File dir = new File(System.getProperty("java.io.tmpdir"), "meari-corelib-" + name);
        deleteTree(dir);
        dir.mkdirs();
        return dir;
    }

    static void deleteTree(File file) {
        File[] children = file.listFiles();
        if (children != null) {
            for (File child : children) deleteTree(child);
        }
        file.delete();
    }

    public static String filePaths() throws IOException {
        File file = new File("/data/app//notes/./today.txt");
        File relative = new File("notes", "a.txt");
        return file.getPath() + " " + file.getName() + " " + file.getParent() + " " + file.isAbsolute()
                + " " + relative.getPath() + " " + relative.isAbsolute() + " " + relative.getParent()
                + " " + new File("/a/b/../c/./d.txt").getCanonicalPath() + " " + new File("/").getName().length()
                + " " + new File("x/").getPath() + " " + file.equals(new File("/data/app/notes/./today.txt"))
                + " " + File.separator + " " + new File(new File("/p"), "q").getParentFile().getPath();
    }

    public static String fileBasics() throws IOException {
        File dir = workDir("basics");
        File file = new File(dir, "a.txt");
        StringBuilder out = new StringBuilder();
        out.append(dir.isDirectory()).append(file.exists()).append(file.createNewFile())
                .append(file.createNewFile()).append(file.exists()).append(file.isFile())
                .append(file.length()).append(' ');
        FileOutputStream stream = new FileOutputStream(file);
        stream.write("hello".getBytes("UTF-8"));
        stream.write('!');
        stream.getFD().sync();
        stream.close();
        FileOutputStream more = new FileOutputStream(file, true);
        more.write(new byte[] {'a', 'b', 'c', 'd'}, 1, 2);
        more.close();
        out.append(file.length()).append(' ').append(file.canRead()).append(file.canWrite())
                .append(file.lastModified() > 0).append(' ');
        File nested = new File(dir, "x/y/z");
        out.append(nested.mkdir()).append(nested.mkdirs()).append(nested.mkdirs())
                .append(nested.isDirectory()).append(' ');
        new File(dir, "x/b.txt").createNewFile();
        String[] names = dir.list();
        Arrays.sort(names);
        File[] inX = new File(dir, "x").listFiles();
        out.append(Arrays.toString(names)).append(inX.length).append(' ');
        File renamed = new File(dir, "renamed.txt");
        out.append(file.renameTo(renamed)).append(file.exists()).append(renamed.length())
                .append(new File(dir, "x").delete()).append(renamed.delete()).append(renamed.delete())
                .append(new File(dir, "none").list() == null).append(new File(dir, "none").length());
        deleteTree(dir);
        return out.append(' ').append(dir.exists()).toString();
    }

    public static String fileStreams() throws IOException {
        File dir = workDir("streams");
        File file = new File(dir, "data.bin");
        FileOutputStream out = new FileOutputStream(file.getPath());
        for (int i = 0; i < 300; i++) out.write(i);
        out.close();
        FileInputStream in = new FileInputStream(file);
        byte[] chunk = new byte[4];
        StringBuilder text = new StringBuilder();
        text.append(in.available()).append(' ').append(in.read()).append(' ').append(in.skip(254))
                .append(' ').append(in.read()).append(' ').append(in.read(chunk)).append(' ')
                .append(Arrays.toString(chunk)).append(' ').append(in.available()).append(' ')
                .append(in.skip(1000)).append(' ').append(in.read()).append(' ').append(in.read(chunk));
        in.close();
        new FileOutputStream(file).close();
        text.append(' ').append(file.length());
        for (File bad : new File[] {new File(dir, "missing.bin"), dir}) {
            try {
                new FileInputStream(bad);
                text.append(" ok");
            } catch (FileNotFoundException e) {
                text.append(" FNFE");
            }
        }
        try {
            new FileOutputStream(new File(dir, "no/such/dir/file"));
            text.append(" ok");
        } catch (FileNotFoundException e) {
            text.append(" FNFE");
        }
        deleteTree(dir);
        return text.toString();
    }

    public static String fileText() throws IOException {
        File dir = workDir("text");
        File file = new File(dir, "memo.txt");
        BufferedWriter writer = new BufferedWriter(new FileWriter(file));
        writer.write("첫째 줄");
        writer.newLine();
        writer.write("second line 😀");
        writer.close();
        FileWriter appender = new FileWriter(file, true);
        appender.write("\n셋째");
        appender.close();
        BufferedReader reader = new BufferedReader(new FileReader(file));
        StringBuilder out = new StringBuilder();
        for (String line; (line = reader.readLine()) != null; ) out.append('[').append(line).append(']');
        reader.close();
        PrintStream printer = new PrintStream(new FileOutputStream(new File(dir, "log.txt")));
        printer.printf("%d개%n", 3);
        printer.close();
        InputStream raw = new BufferedInputStream(new FileInputStream(new File(dir, "log.txt")));
        int bytes = 0;
        while (raw.read() != -1) bytes++;
        raw.close();
        String[] names = dir.list();
        Arrays.sort(names);
        out.append(' ').append(file.length()).append(' ').append(bytes).append(' ').append(Arrays.toString(names));
        deleteTree(dir);
        return out.toString();
    }

    // ---- 스레드 ----
    // 결과가 스레드들이 도는 순서에 기대지 않게 쓴다: 다 끝난 뒤의 값만 본다.

    /** 스레드 셋이 따로 계산하고, 다 끝나기를 기다렸다가 결과를 모은다. */
    public static String threadJoin() throws InterruptedException {
        final long[] sums = new long[3];
        Thread[] threads = new Thread[3];
        for (int i = 0; i < threads.length; i++) {
            final int index = i;
            threads[i] = new Thread(new Runnable() {
                @Override
                public void run() {
                    long sum = 0;
                    for (int n = 1; n <= 1000 * (index + 1); n++) sum += n;
                    sums[index] = sum;
                }
            });
        }
        String before = threads[0].isAlive() + "";
        for (Thread thread : threads) thread.start();
        for (Thread thread : threads) thread.join();
        return before + " " + Arrays.toString(sums) + " " + threads[2].isAlive();
    }

    static int sharedCount;

    /** 스레드 넷이 같은 숫자를 synchronized 안에서 올린다. 하나도 빠지지 않아야 한다. */
    public static String threadSynchronized() throws InterruptedException {
        final Object lock = new Object();
        sharedCount = 0;
        Thread[] threads = new Thread[4];
        for (int i = 0; i < threads.length; i++) {
            threads[i] = new Thread() {
                @Override
                public void run() {
                    for (int n = 0; n < 3000; n++) {
                        synchronized (lock) {
                            int seen = sharedCount;
                            if (n % 500 == 0) Thread.yield();
                            sharedCount = seen + 1;
                        }
                    }
                }
            };
            threads[i].start();
        }
        for (Thread thread : threads) thread.join();
        return sharedCount + " " + Thread.holdsLock(lock);
    }

    /** 칸이 하나뿐인 상자: 넣는 쪽과 꺼내는 쪽이 wait·notifyAll로 차례를 맞춘다. */
    static class Box {
        private Integer value;

        synchronized void put(int next) throws InterruptedException {
            while (value != null) wait();
            value = next;
            notifyAll();
        }

        synchronized int take() throws InterruptedException {
            while (value == null) wait();
            int taken = value;
            value = null;
            notifyAll();
            return taken;
        }
    }

    public static String threadWaitNotify() throws InterruptedException {
        final Box box = new Box();
        final StringBuilder got = new StringBuilder();
        Thread producer = new Thread(new Runnable() {
            @Override
            public void run() {
                try {
                    for (int n = 1; n <= 6; n++) box.put(n * n);
                } catch (InterruptedException e) {
                    got.append("interrupted");
                }
            }
        });
        producer.start();
        for (int n = 0; n < 6; n++) got.append(box.take()).append(' ');
        producer.join();
        String noLock;
        try {
            box.notify();
            noLock = "no error";
        } catch (IllegalMonitorStateException e) {
            noLock = "needs lock";
        }
        return got + noLock;
    }

    /** 잠든 시간이 짧은 스레드부터 깨어난다. */
    public static String threadSleepOrder() throws InterruptedException {
        final List<String> order = Collections.synchronizedList(new ArrayList<String>());
        String[] names = {"c", "a", "b"};
        final int[] naps = {360, 120, 240};
        Thread[] threads = new Thread[3];
        for (int i = 0; i < threads.length; i++) {
            final int nap = naps[i];
            threads[i] = new Thread(names[i]) {
                @Override
                public void run() {
                    try {
                        Thread.sleep(nap);
                    } catch (InterruptedException e) {
                        return;
                    }
                    order.add(Thread.currentThread().getName());
                }
            };
            threads[i].start();
        }
        long start = System.nanoTime();
        for (Thread thread : threads) thread.join();
        long millis = (System.nanoTime() - start) / 1000000;
        return order + " " + (millis >= 300) + " " + (millis < 5000);
    }

    /** 잠든 스레드를 깨우면 그 자리에서 InterruptedException이 난다. */
    public static String threadInterrupt() throws InterruptedException {
        final StringBuilder out = new StringBuilder();
        Thread sleeper = new Thread() {
            @Override
            public void run() {
                try {
                    Thread.sleep(60000);
                    out.append("woke");
                } catch (InterruptedException e) {
                    out.append("interrupted ").append(isInterrupted());
                }
            }
        };
        sleeper.start();
        Thread.sleep(50);
        sleeper.interrupt();
        sleeper.join();
        // 깨우기 요청은 자기 자신에게도 걸 수 있고, 다음에 잠들 때 예외가 된다.
        Thread.currentThread().interrupt();
        out.append(' ').append(Thread.currentThread().isInterrupted());
        try {
            Thread.sleep(10);
            out.append(" slept");
        } catch (InterruptedException e) {
            out.append(" refused ").append(Thread.interrupted());
        }
        return out.toString();
    }

    /** ThreadLocal의 값은 스레드마다 따로다. */
    public static String threadLocals() throws InterruptedException {
        final ThreadLocal<String> local = new ThreadLocal<String>() {
            @Override
            protected String initialValue() {
                return "없음";
            }
        };
        local.set("main");
        final String[] seen = new String[2];
        Thread other = new Thread() {
            @Override
            public void run() {
                seen[0] = local.get();
                local.set("other");
                seen[1] = local.get();
            }
        };
        other.start();
        other.join();
        return seen[0] + " " + seen[1] + " " + local.get();
    }

    /** 옛 컬렉션: Hashtable과 Enumeration, Vector. */
    public static String oldCollections() {
        Hashtable<String, Integer> table = new Hashtable<String, Integer>();
        table.put("one", 1);
        table.put("two", 2);
        table.put("three", 3);
        int sum = 0;
        int count = 0;
        for (Enumeration<String> keys = table.keys(); keys.hasMoreElements();) {
            sum += table.get(keys.nextElement());
            count++;
        }
        String out = count + " " + sum + " " + table.get("two") + " " + table.get("none")
                + " " + table.containsKey("one") + " " + table.size();
        try {
            table.put("bad", null);
            out += " null-ok";
        } catch (NullPointerException e) {
            out += " npe";
        }
        table.remove("one");
        table.clear();
        out += " " + table.isEmpty();
        Vector<String> vector = new Vector<String>();
        vector.addElement("a");
        vector.add("b");
        vector.insertElementAt("z", 0);
        out += " " + vector + " " + vector.elementAt(1) + " " + vector.indexOf("b")
                + " " + vector.firstElement() + " " + vector.lastElement();
        vector.removeElementAt(0);
        StringBuilder all = new StringBuilder();
        for (Enumeration<String> e = vector.elements(); e.hasMoreElements();) {
            all.append(e.nextElement());
        }
        return out + " " + all + " " + vector.size();
    }

    /** Stack: 쌓고 꺼내기, 비었을 때의 예외. */
    public static String stack() {
        Stack<Integer> stack = new Stack<Integer>();
        stack.push(1);
        stack.push(2);
        stack.push(3);
        String out = stack.peek() + " " + stack.pop() + " " + stack.search(1) + " " + stack
                + " " + stack.empty();
        stack.pop();
        stack.pop();
        try {
            stack.pop();
            out += " popped";
        } catch (java.util.EmptyStackException e) {
            out += " empty";
        }
        return out + " " + stack.empty();
    }

    /** BigInteger: 글자로 읽고 쓰기, 사칙연산, 거듭제곱, 비트, 나머지 계산. */
    public static String bigIntegers() {
        java.math.BigInteger a = new java.math.BigInteger("123456789012345678901234567890");
        java.math.BigInteger b = new java.math.BigInteger("-987654321098765432109876543210");
        java.math.BigInteger small = java.math.BigInteger.valueOf(97);
        StringBuilder out = new StringBuilder();
        out.append(a.add(b)).append(' ').append(a.subtract(b)).append(' ');
        out.append(a.multiply(b)).append(' ').append(b.divide(small)).append(' ');
        out.append(b.remainder(small)).append(' ').append(b.mod(small)).append(' ');
        java.math.BigInteger[] parts = a.divideAndRemainder(java.math.BigInteger.valueOf(-1000));
        out.append(parts[0]).append('/').append(parts[1]).append(' ');
        out.append(java.math.BigInteger.valueOf(2).pow(200)).append(' ');
        out.append(a.gcd(b)).append(' ').append(a.negate().abs().equals(a)).append(' ');
        out.append(a.compareTo(b)).append(b.signum()).append(' ');
        out.append(a.toString(16)).append(' ').append(b.toString(2).length()).append(' ');
        out.append(new java.math.BigInteger("-ff", 16)).append(' ');
        out.append(a.bitLength()).append(' ').append(b.bitLength()).append(' ');
        out.append(a.bitCount()).append(' ').append(a.testBit(0)).append(a.testBit(1)).append(' ');
        out.append(a.shiftLeft(70)).append(' ').append(b.shiftRight(70)).append(' ');
        out.append(a.and(b)).append(' ').append(a.or(b)).append(' ').append(a.xor(b)).append(' ');
        out.append(b.not()).append(' ').append(a.longValue()).append(' ').append(b.intValue());
        out.append(' ').append(a.doubleValue()).append(' ');
        out.append(small.modPow(java.math.BigInteger.valueOf(1000), a)).append(' ');
        out.append(small.modInverse(java.math.BigInteger.valueOf(1000007))).append(' ');
        out.append(small.isProbablePrime(20)).append(a.isProbablePrime(20)).append(' ');
        out.append(java.util.Arrays.toString(java.math.BigInteger.valueOf(-256).toByteArray()));
        out.append(' ').append(new java.math.BigInteger(new byte[] {-1, 0, 1})).append(' ');
        out.append(new java.math.BigInteger(1, new byte[] {-1, 0, 1})).append(' ');
        out.append(a.min(b).equals(b)).append(a.max(b).equals(a)).append(' ');
        out.append(java.math.BigInteger.ZERO.negate()).append(java.math.BigInteger.TEN.pow(0));
        try {
            a.divide(java.math.BigInteger.ZERO);
            out.append(" divided");
        } catch (ArithmeticException e) {
            out.append(" zero");
        }
        try {
            new java.math.BigInteger("12x4");
            out.append(" parsed");
        } catch (NumberFormatException e) {
            out.append(" bad");
        }
        return out.toString();
    }

    /** BigDecimal: 소수점 자리, 사칙연산, 반올림 방식, 글자로 쓰기. */
    public static String bigDecimals() {
        java.math.BigDecimal a = new java.math.BigDecimal("1234.5678");
        java.math.BigDecimal b = new java.math.BigDecimal("-0.00012");
        StringBuilder out = new StringBuilder();
        out.append(a.add(b)).append(' ').append(a.subtract(b)).append(' ');
        out.append(a.multiply(b)).append(' ');
        out.append(a.divide(b, 10, java.math.RoundingMode.HALF_UP)).append(' ');
        out.append(a.divide(new java.math.BigDecimal("8"))).append(' ');
        out.append(a.scale()).append(a.precision()).append(a.signum()).append(' ');
        out.append(a.unscaledValue()).append(' ').append(b.negate()).append(' ');
        out.append(a.pow(3)).append(' ').append(a.setScale(2, java.math.RoundingMode.DOWN));
        out.append(' ').append(a.movePointLeft(6)).append(' ').append(a.movePointRight(6));
        out.append(' ').append(new java.math.BigDecimal("1.200").stripTrailingZeros());
        out.append(' ').append(new java.math.BigDecimal("100").stripTrailingZeros());
        out.append(' ').append(new java.math.BigDecimal("100").stripTrailingZeros().toPlainString());
        out.append(' ').append(new java.math.BigDecimal("1E+3").toPlainString());
        out.append(' ').append(new java.math.BigDecimal("0.0000001234"));
        out.append(' ').append(new java.math.BigDecimal("0.0000001234").toEngineeringString());
        out.append(' ').append(new java.math.BigDecimal("12345678901234567890.5").toBigInteger());
        out.append(' ').append(a.compareTo(b)).append(a.equals(new java.math.BigDecimal("1234.56780")));
        out.append(a.compareTo(new java.math.BigDecimal("1234.56780")));
        out.append(' ').append(java.math.BigDecimal.valueOf(2.5)).append(' ');
        out.append(java.math.BigDecimal.valueOf(123456789L, 4)).append(' ');
        out.append(new java.math.BigDecimal(0.1).toString().length()).append(' ');
        out.append(a.doubleValue()).append(' ').append(a.intValue()).append(' ');
        out.append(a.remainder(new java.math.BigDecimal("7"))).append(' ');
        out.append(a.divideToIntegralValue(new java.math.BigDecimal("7"))).append(' ');
        out.append(a.round(new java.math.MathContext(3))).append(' ');
        out.append(new java.math.BigDecimal("2").divide(new java.math.BigDecimal("3"),
                java.math.MathContext.DECIMAL32)).append(' ');
        out.append(a.max(b)).append(' ').append(a.min(b).abs()).append(' ').append(a.ulp());
        try {
            java.math.BigDecimal.ONE.divide(new java.math.BigDecimal("3"));
            out.append(" exact");
        } catch (ArithmeticException e) {
            out.append(" endless");
        }
        return out.toString();
    }

    /** BigDecimal의 반올림 방식 여덟 가지를 양수·음수의 절반 값에 적용한다. */
    public static String bigDecimalRounding() {
        String[] values = {"2.5", "-2.5", "3.5", "-3.5", "2.51", "-2.49", "2.0"};
        StringBuilder out = new StringBuilder();
        for (java.math.RoundingMode mode : java.math.RoundingMode.values()) {
            out.append(mode).append(':');
            for (String value : values) {
                try {
                    out.append(new java.math.BigDecimal(value).setScale(0, mode)).append(',');
                } catch (ArithmeticException e) {
                    out.append("x,");
                }
            }
            out.append(' ');
        }
        return out.toString().trim();
    }

    /** 정규식: 찾기, 묶음, 바꾸기, 나누기. */
    // ---- 날짜와 숫자 서식 ----
    // 결과가 컴퓨터의 시간대와 언어에 따라 달라지지 않게 시간대와 언어를 언제나 적어 준다.

    static java.text.SimpleDateFormat dateFormat(String pattern, String zone) {
        java.text.SimpleDateFormat format =
                new java.text.SimpleDateFormat(pattern, java.util.Locale.US);
        format.setTimeZone(java.util.TimeZone.getTimeZone(zone));
        return format;
    }

    public static String dates() {
        StringBuilder out = new StringBuilder();
        java.util.Date zero = new java.util.Date(0);
        java.util.Date later = new java.util.Date(1700000000123L);
        out.append(zero.getTime()).append(' ').append(later.getTime());
        out.append(' ').append(zero.before(later)).append(later.after(zero));
        out.append(zero.compareTo(later)).append(zero.equals(new java.util.Date(0)));
        out.append(' ').append(later.hashCode());
        out.append('|').append(dateFormat("yyyy-MM-dd HH:mm:ss.SSS Z", "UTC").format(zero));
        out.append('|').append(dateFormat("yyyy-MM-dd HH:mm:ss.SSS Z", "UTC").format(later));
        out.append('|').append(dateFormat("yyyy-MM-dd'T'HH:mm:ssZ", "Asia/Seoul").format(later));
        out.append('|').append(dateFormat("EEE, d MMM yyyy h:mm a", "GMT+05:30").format(later));
        out.append('|').append(dateFormat("EEEE MMMM dd yy G D w", "UTC").format(later));
        out.append('|').append(dateFormat("yyyy.MM.dd K:mm a, k 'o''clock'", "GMT-08:00")
                .format(new java.util.Date(86399000L)));
        // 1970년 앞과 먼 뒷날.
        out.append('|').append(dateFormat("yyyy-MM-dd HH:mm:ss", "UTC")
                .format(new java.util.Date(-1L)));
        out.append('|').append(dateFormat("yyyy-MM-dd EEE", "UTC")
                .format(new java.util.Date(-2208988800000L)));
        out.append('|').append(dateFormat("yyyy-MM-dd EEE", "UTC")
                .format(new java.util.Date(4102444800000L)));
        return out.toString();
    }

    public static String dateParsing() throws Exception {
        StringBuilder out = new StringBuilder();
        out.append(dateFormat("yyyy-MM-dd HH:mm:ss", "UTC").parse("2024-02-29 13:05:09").getTime());
        out.append(' ').append(dateFormat("yyyy-MM-dd HH:mm", "Asia/Seoul")
                .parse("2024-02-29 13:05").getTime());
        out.append(' ').append(dateFormat("d MMM yyyy h:mm a", "UTC")
                .parse("3 Oct 1999 11:59 PM").getTime());
        out.append(' ').append(dateFormat("yyyy-MM-dd'T'HH:mm:ssZ", "UTC")
                .parse("2001-07-04T12:08:56-0700").getTime());
        out.append(' ').append(dateFormat("EEEE, MMMM d, yyyy", "UTC")
                .parse("Friday, March 15, 2024").getTime());
        out.append(' ').append(dateFormat("yyyyMMdd", "UTC").parse("19700102").getTime());
        try {
            dateFormat("yyyy-MM-dd", "UTC").parse("어제");
            out.append(" 읽힘");
        } catch (java.text.ParseException e) {
            out.append(" ParseException@").append(e.getErrorOffset());
        }
        java.text.ParsePosition position = new java.text.ParsePosition(3);
        java.util.Date part = dateFormat("HH:mm", "UTC").parse("at 07:45 sharp", position);
        out.append(' ').append(part.getTime()).append('@').append(position.getIndex());
        // 엄격하게 읽으면 없는 날짜는 받지 않는다.
        java.text.SimpleDateFormat strict = dateFormat("yyyy-MM-dd", "UTC");
        out.append(' ').append(strict.parse("2023-02-31").getTime());
        strict.setLenient(false);
        try {
            strict.parse("2023-02-31");
            out.append(" 읽힘");
        } catch (java.text.ParseException e) {
            out.append(" 없는날짜");
        }
        out.append(' ').append(dateFormat("yyyy-MM-dd", "UTC").toPattern());
        return out.toString();
    }

    public static String calendars() {
        StringBuilder out = new StringBuilder();
        java.util.Calendar c = new java.util.GregorianCalendar(
                java.util.TimeZone.getTimeZone("UTC"), java.util.Locale.US);
        c.clear();
        c.set(2024, java.util.Calendar.JANUARY, 31, 23, 59, 58);
        out.append(c.getTimeInMillis());
        out.append(' ').append(c.get(java.util.Calendar.DAY_OF_WEEK));
        out.append(' ').append(c.get(java.util.Calendar.DAY_OF_YEAR));
        out.append(' ').append(c.get(java.util.Calendar.WEEK_OF_YEAR));
        out.append(' ').append(c.getActualMaximum(java.util.Calendar.DAY_OF_MONTH));
        c.add(java.util.Calendar.MONTH, 1);
        out.append('|').append(c.get(java.util.Calendar.YEAR)).append('-')
                .append(c.get(java.util.Calendar.MONTH) + 1).append('-')
                .append(c.get(java.util.Calendar.DAY_OF_MONTH));
        c.add(java.util.Calendar.SECOND, 3);
        out.append(' ').append(c.get(java.util.Calendar.MONTH) + 1).append('/')
                .append(c.get(java.util.Calendar.DAY_OF_MONTH)).append(' ')
                .append(c.get(java.util.Calendar.HOUR_OF_DAY)).append(':')
                .append(c.get(java.util.Calendar.MINUTE)).append(':')
                .append(c.get(java.util.Calendar.SECOND));
        c.roll(java.util.Calendar.DAY_OF_MONTH, 5);
        out.append(' ').append(c.get(java.util.Calendar.DAY_OF_MONTH));
        c.set(java.util.Calendar.DAY_OF_WEEK, java.util.Calendar.MONDAY);
        out.append(' ').append(c.get(java.util.Calendar.DAY_OF_MONTH));
        c.add(java.util.Calendar.YEAR, -124);
        out.append('|').append(c.get(java.util.Calendar.YEAR)).append(' ')
                .append(c.getActualMaximum(java.util.Calendar.DAY_OF_YEAR)).append(' ')
                .append(c.get(java.util.Calendar.AM_PM)).append(c.get(java.util.Calendar.HOUR));
        java.util.GregorianCalendar g = new java.util.GregorianCalendar(
                java.util.TimeZone.getTimeZone("Asia/Seoul"), java.util.Locale.US);
        g.setTimeInMillis(1700000000123L);
        out.append('|').append(g.get(java.util.Calendar.YEAR)).append(' ')
                .append(g.get(java.util.Calendar.HOUR_OF_DAY)).append(' ')
                .append(g.get(java.util.Calendar.ZONE_OFFSET)).append(' ')
                .append(g.get(java.util.Calendar.DST_OFFSET)).append(' ')
                .append(g.get(java.util.Calendar.MILLISECOND)).append(' ')
                .append(g.isLeapYear(1900)).append(g.isLeapYear(2000)).append(g.isLeapYear(2024));
        java.util.Calendar other = (java.util.Calendar) g.clone();
        other.add(java.util.Calendar.DAY_OF_MONTH, 1);
        out.append(' ').append(g.before(other)).append(g.equals(other)).append(g.compareTo(other));
        out.append(' ').append(other.getTime().getTime() - g.getTime().getTime());
        // 시간대.
        java.util.TimeZone seoul = java.util.TimeZone.getTimeZone("Asia/Seoul");
        out.append('|').append(seoul.getID()).append(' ').append(seoul.getRawOffset())
                .append(' ').append(seoul.getOffset(0L)).append(' ')
                .append(seoul.inDaylightTime(new java.util.Date(0)));
        out.append(' ').append(java.util.TimeZone.getTimeZone("GMT+9").getRawOffset());
        out.append(' ').append(java.util.TimeZone.getTimeZone("GMT-03:30").getID());
        out.append(' ').append(java.util.TimeZone.getTimeZone("UTC").getRawOffset());
        return out.toString();
    }

    public static String decimalFormats() throws Exception {
        java.text.DecimalFormatSymbols us = new java.text.DecimalFormatSymbols(java.util.Locale.US);
        StringBuilder out = new StringBuilder();
        String[] patterns = {"#,##0.00", "0.###", "#", "000.0", "#,##0%", "$#,##0.00;($#,##0.00)",
                "0.00E0", "#.##", "'#'0"};
        double[] values = {0, 1234567.891, -1234.5, 0.125, 2.675, 0.5, 1.5, 999.995, 1e-4};
        for (String pattern : patterns) {
            java.text.DecimalFormat format = new java.text.DecimalFormat(pattern, us);
            out.append(pattern).append(':');
            for (double value : values) {
                out.append(' ').append(format.format(value));
            }
            out.append(' ').append(format.format(9007199254740993L));
            out.append('|');
        }
        java.text.DecimalFormat plain = new java.text.DecimalFormat("#,##0.###", us);
        out.append(plain.parse("1,234.5").getClass().getSimpleName()).append(plain.parse("1,234.5"));
        out.append(' ').append(plain.parse("-42").getClass().getSimpleName()).append(plain.parse("-42"));
        out.append(' ').append(plain.parse("12abc"));
        try {
            plain.parse("abc");
            out.append(" 읽힘");
        } catch (java.text.ParseException e) {
            out.append(" ParseException");
        }
        plain.setMinimumFractionDigits(2);
        plain.setMaximumFractionDigits(2);
        plain.setRoundingMode(java.math.RoundingMode.HALF_UP);
        out.append(' ').append(plain.format(1.005)).append(' ').append(plain.format(2.5));
        plain.setGroupingUsed(false);
        out.append(' ').append(plain.format(1234567)).append(' ')
                .append(plain.format(new java.math.BigDecimal("123456789012345678901234567890.125")));
        out.append(' ').append(new java.text.DecimalFormat("0.0", us).format(Double.NaN));
        java.text.NumberFormat number = java.text.NumberFormat.getInstance(java.util.Locale.US);
        out.append(' ').append(number.format(1234567.8912)).append(' ').append(number.format(-5));
        java.text.NumberFormat whole = java.text.NumberFormat.getIntegerInstance(java.util.Locale.US);
        out.append(' ').append(whole.format(2.5)).append(' ').append(whole.format(3.5));
        java.text.NumberFormat percent = java.text.NumberFormat.getPercentInstance(java.util.Locale.US);
        out.append(' ').append(percent.format(0.256));
        return out.toString();
    }

    // ---- JSON ----
    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    @java.lang.annotation.Target(java.lang.annotation.ElementType.METHOD)
    @interface Marked {
        String value() default "";
    }

    // 자잘한 것들: 고유 번호, Base64, 비트 묶음, 주석이 붙은 메서드, 보안 예외, 클래스 사이의 관계.
    @Marked("표시")
    public static String smallUtilities() throws Exception {
        StringBuilder out = new StringBuilder();
        java.util.UUID id = java.util.UUID.fromString("123e4567-e89b-42d3-a456-426614174000");
        out.append(id).append(' ').append(id.version()).append(id.variant());
        out.append(' ').append(Long.toHexString(id.getMostSignificantBits()));
        out.append(' ').append(Long.toHexString(id.getLeastSignificantBits()));
        out.append(' ').append(id.equals(new java.util.UUID(id.getMostSignificantBits(),
                id.getLeastSignificantBits()))).append(id.hashCode());
        out.append(' ').append(id.compareTo(java.util.UUID.fromString(
                "123e4567-e89b-42d3-a456-426614174001")));
        out.append(' ').append(java.util.UUID.fromString("1-2-3-4-5"));
        java.util.UUID made = java.util.UUID.randomUUID();
        out.append(' ').append(made.version()).append(made.variant())
                .append(made.toString().length())
                .append(made.equals(java.util.UUID.randomUUID()));
        try {
            java.util.UUID.fromString("nope");
            out.append(" 읽힘");
        } catch (IllegalArgumentException e) {
            out.append(" 틀림");
        }

        byte[] data = new byte[70];
        for (int i = 0; i < data.length; i++) data[i] = (byte) (i * 37 + 250);
        String plain = java.util.Base64.getEncoder().encodeToString(data);
        out.append('|').append(plain);
        out.append(' ').append(java.util.Base64.getUrlEncoder().withoutPadding()
                .encodeToString(data));
        out.append(' ').append(java.util.Base64.getMimeEncoder().encodeToString(data)
                .replace("\r\n", "/줄/"));
        out.append(' ').append(Arrays.equals(data, java.util.Base64.getDecoder().decode(plain)));
        out.append(java.util.Base64.getEncoder().encodeToString(new byte[0]).length());
        out.append(' ').append(new String(java.util.Base64.getDecoder().decode("66mU7JWE66as"),
                "UTF-8"));
        out.append(' ').append(java.util.Base64.getEncoder().encodeToString("a".getBytes("UTF-8")))
                .append(java.util.Base64.getEncoder().encodeToString("ab".getBytes("UTF-8")));
        try {
            java.util.Base64.getDecoder().decode("a b=");
            out.append(" 읽힘");
        } catch (IllegalArgumentException e) {
            out.append(" 틀림");
        }

        java.util.BitSet bits = new java.util.BitSet();
        bits.set(1);
        bits.set(5, 9);
        bits.set(70);
        out.append('|').append(bits).append(' ').append(bits.cardinality()).append(bits.length());
        out.append(' ').append(bits.get(6)).append(bits.get(9)).append(bits.nextSetBit(9))
                .append(' ').append(bits.nextClearBit(5));
        java.util.BitSet other = new java.util.BitSet();
        other.set(6, 72);
        bits.and(other);
        out.append(' ').append(bits);
        bits.flip(0, 3);
        bits.clear(70);
        out.append(' ').append(bits).append(bits.isEmpty());

        out.append('|').append(Number.class.isAssignableFrom(Integer.class))
                .append(Integer.class.isAssignableFrom(Number.class))
                .append(Comparable.class.isAssignableFrom(String.class))
                .append(Object.class.isAssignableFrom(int[].class));
        try {
            throw new SecurityException("안 됨");
        } catch (RuntimeException e) {
            out.append(' ').append(e.getMessage()).append(e instanceof SecurityException);
        }
        out.append(' ').append(java.lang.annotation.RetentionPolicy.valueOf("RUNTIME").ordinal())
                .append(java.lang.annotation.ElementType.METHOD.name());
        return out.toString();
    }

    // 요즘 자바에 덧붙은 것들: 내림 나눗셈, 넘침을 알리는 셈, 값의 해시, 바이트 버퍼, 람다용 인터페이스.
    public static String newerAdditions() {
        StringBuilder out = new StringBuilder();
        int[][] pairs = {{7, 2}, {-7, 2}, {7, -2}, {-7, -2}, {6, 3}, {-6, 3}, {0, 5},
                {Integer.MIN_VALUE, -1}};
        for (int[] pair : pairs) {
            out.append(Math.floorDiv(pair[0], pair[1])).append('/')
                    .append(Math.floorMod(pair[0], pair[1])).append(' ');
        }
        out.append(Math.floorDiv(-7000000000L, 3L)).append('/')
                .append(Math.floorMod(-7000000000L, 3L)).append(' ')
                .append(Math.floorDiv(Long.MIN_VALUE, -1L));
        try {
            Math.floorDiv(1, 0);
            out.append(" 나눔");
        } catch (ArithmeticException e) {
            out.append(" 0으로");
        }
        out.append(' ').append(Math.addExact(2, 3)).append(Math.multiplyExact(4L, 5L))
                .append(Math.subtractExact(1, 2)).append(Math.toIntExact(99L));
        try {
            Math.addExact(Integer.MAX_VALUE, 1);
            out.append(" 더함");
        } catch (ArithmeticException e) {
            out.append(" 넘침");
        }
        try {
            Math.multiplyExact(Long.MAX_VALUE, 2L);
            out.append(" 곱함");
        } catch (ArithmeticException e) {
            out.append(" 넘침");
        }
        out.append(' ').append(Integer.hashCode(-5)).append(Long.hashCode(1L << 40))
                .append(Boolean.hashCode(true)).append(Boolean.hashCode(false))
                .append(Character.hashCode('A'));
        out.append(' ').append(Integer.sum(2, 3)).append(Integer.max(2, 3)).append(Integer.min(2, 3))
                .append(Long.sum(2L, 3L)).append(Long.max(-2L, -3L)).append(Long.min(-2L, -3L));

        StringBuilder swapped = new StringBuilder("0123456789");
        swapped.replace(2, 5, "가나").replace(0, 0, "<").replace(8, 99, ">").replace(3, 3, "");
        out.append(' ').append(swapped);
        try {
            swapped.replace(5, 2, "x");
            out.append(" 바뀜");
        } catch (StringIndexOutOfBoundsException e) {
            out.append(" 거꾸로");
        }
        out.append(new StringBuffer("abc").replace(1, 2, "ZZ"));

        java.nio.ByteBuffer buffer = java.nio.ByteBuffer.allocate(20);
        buffer.putInt(0x01020304).putShort((short) 0x0506).put((byte) 7);
        buffer.order(java.nio.ByteOrder.LITTLE_ENDIAN).putInt(0x01020304).putLong(-2L);
        out.append('|').append(buffer.position()).append(buffer.remaining())
                .append(Arrays.toString(Arrays.copyOf(buffer.array(), 12)));
        buffer.flip();
        out.append(buffer.limit()).append(buffer.order(java.nio.ByteOrder.BIG_ENDIAN).getInt())
                .append(' ').append(buffer.getShort()).append(buffer.get());
        buffer.order(java.nio.ByteOrder.LITTLE_ENDIAN);
        out.append(' ').append(Integer.toHexString(buffer.getInt())).append(buffer.getLong())
                .append(buffer.hasRemaining()).append(buffer.getShort(4));
        try {
            buffer.get();
            out.append(" 읽힘");
        } catch (java.nio.BufferUnderflowException e) {
            out.append(" 모자람");
        }
        try {
            java.nio.ByteBuffer.allocate(1).putShort((short) 1);
            out.append(" 써짐");
        } catch (java.nio.BufferOverflowException e) {
            out.append(" 넘침");
        }
        java.nio.ByteBuffer wrapped = java.nio.ByteBuffer.wrap(new byte[] {1, 2, 3, 4, 5}, 1, 3);
        out.append(' ').append(wrapped.remaining()).append(wrapped.get()).append(wrapped.get(0))
                .append(wrapped.putShort(1, (short) 0x0a0b).getShort(1));
        try {
            wrapped.putDouble(0, 1.5);
            out.append(" 써짐");
        } catch (IndexOutOfBoundsException e) {
            out.append(" 자리없음");
        }
        java.nio.ByteBuffer part = wrapped.slice();
        out.append(' ').append(part.capacity()).append(part.position()).append(part.get(0))
                .append(part.put(0, (byte) 9).get(0)).append(wrapped.get(2));

        java.util.function.IntFunction<String> stars = n -> "*" + n;
        java.util.function.Function<String, Integer> length = String::length;
        java.util.function.Supplier<String> word = () -> "낱말";
        java.util.function.Predicate<String> empty = String::isEmpty;
        java.util.function.BiFunction<Integer, Integer, Integer> add = Integer::sum;
        out.append('|').append(stars.apply(3)).append(length.apply("넷글자임")).append(word.get())
                .append(empty.test("")).append(add.apply(4, 5));
        return out.toString();
    }

    // org.json은 진짜 자바에 없어서, 기대 결과를 만들 때는 메아리가 가져온 것과 같은 소스를 함께
    // 컴파일해 돌린다 (build.sh). 같은 코드가 메아리에서도 같은 답을 내는지 보는 검사다.

    public static String json() throws Exception {
        StringBuilder out = new StringBuilder();
        org.json.JSONObject object = new org.json.JSONObject(
                "{\"이름\": \"메아리\", \"판\": 3, \"비율\": 0.25, \"큰수\": 12345678901234,"
                + " \"켜짐\": true, \"없음\": null, \"목록\": [1, \"둘\", [3.5, false], {\"a\": \"b\"}],"
                + " \"글\": \"줄\\n바꿈 \\u0041 \\\"따옴표\\\" \\/\"}");
        out.append(object.getString("이름")).append(' ').append(object.getInt("판"));
        out.append(' ').append(object.getDouble("비율")).append(' ').append(object.getLong("큰수"));
        out.append(' ').append(object.getBoolean("켜짐")).append(' ').append(object.isNull("없음"));
        out.append(' ').append(object.has("없는것")).append(' ').append(object.optString("없는것", "기본"));
        out.append(' ').append(object.optInt("이름", -1)).append(' ').append(object.length());
        org.json.JSONArray list = object.getJSONArray("목록");
        out.append('|').append(list.length()).append(' ').append(list.getInt(0)).append(' ')
                .append(list.getString(1)).append(' ').append(list.getJSONArray(2).getDouble(0))
                .append(' ').append(list.getJSONArray(2).getBoolean(1)).append(' ')
                .append(list.getJSONObject(3).getString("a")).append(' ').append(list.opt(9));
        out.append('|').append(object.getString("글").replace('\n', '/'));
        out.append('|').append(object.toString());
        out.append('|').append(list.toString(2).replace('\n', '/'));
        // 만들기.
        org.json.JSONObject made = new org.json.JSONObject();
        made.put("b", 1).put("a", "x\ty").put("c", 1.5).put("d", org.json.JSONObject.NULL);
        made.put("e", new org.json.JSONArray().put(1).put(true).put("s").put(2.0));
        made.accumulate("f", 1);
        made.accumulate("f", 2);
        made.put("g", new org.json.JSONArray(Arrays.asList("가", 2, null)));
        made.put("h", new org.json.JSONArray(new int[] {7, 8, 9}));
        out.append('|').append(made.toString());
        made.remove("b");
        Iterator<String> keys = made.keys();
        out.append('|');
        while (keys.hasNext()) out.append(keys.next());
        out.append(' ').append(made.names().length());
        out.append(' ').append(org.json.JSONObject.quote("따\"옴\\표"));
        out.append(' ').append(org.json.JSONObject.numberToString(Double.valueOf(3.0)));
        out.append(' ').append(new org.json.JSONStringer().object().key("k").array().value(1)
                .value("v").endArray().endObject().toString());
        // 틀린 것들.
        String[] bad = {"{", "[1,", "{\"a\" 1}", "tru", "{\"a\":}", ""};
        for (String text : bad) {
            try {
                new org.json.JSONTokener(text).nextValue().toString();
                new org.json.JSONObject(text);
                out.append(" 읽힘");
            } catch (org.json.JSONException e) {
                out.append(" 틀림");
            }
        }
        try {
            object.getInt("이름");
        } catch (org.json.JSONException e) {
            out.append(' ').append(e.getMessage());
        }
        try {
            made.put("nan", Double.NaN);
        } catch (org.json.JSONException e) {
            out.append(' ').append(e.getMessage());
        }
        return out.toString();
    }

    public static String regex() {
        StringBuilder out = new StringBuilder();
        java.util.regex.Pattern date = java.util.regex.Pattern.compile("(\\d{4})-(\\d\\d)-(\\d\\d)");
        java.util.regex.Matcher m = date.matcher("2020-01-02에서 2021-12-31까지");
        while (m.find()) {
            out.append(m.group()).append('@').append(m.start()).append('-').append(m.end())
                    .append(':').append(m.group(1)).append('/').append(m.group(3)).append(' ');
        }
        out.append(m.groupCount()).append(' ');
        out.append("a1b22c333".replaceAll("[0-9]+", "#")).append(' ');
        out.append("1,234,567".replaceAll(",", "")).append(' ');
        out.append("hello world".replaceAll("(\\w+) (\\w+)", "$2 $1")).append(' ');
        out.append("aaa".replaceFirst("a", "\\$")).append(' ');
        out.append("abc".replaceAll("x*", "-")).append(' ');
        out.append("한글 abc 가나".replaceAll("\\w", "_")).append(' ');
        out.append("abc".matches("[a-c]+")).append("abcd".matches("[a-c]+"));
        out.append("Hello".matches("(?i)hello")).append(' ');
        out.append(java.util.Arrays.toString("a1b22c333d".split("\\d+"))).append(' ');
        out.append(java.util.Arrays.toString(" a  b c ".split("\\s+"))).append(' ');
        out.append(java.util.Arrays.toString("a,b;c,,".split("[,;]"))).append(' ');
        out.append(java.util.Arrays.toString("a,b;c,,".split("[,;]", -1))).append(' ');
        out.append(java.util.Arrays.toString("a,b;c".split("[,;]", 2))).append(' ');
        out.append(java.util.Arrays.toString("abc".split(""))).append(' ');
        out.append(java.util.Arrays.toString("a.b".split("\\."))).append(' ');
        out.append(java.util.Arrays.toString("a|b".split("\\|"))).append(' ');
        java.util.regex.Matcher look = java.util.regex.Pattern.compile("ab").matcher("abab!");
        out.append(look.lookingAt()).append(look.matches()).append(look.find(1)).append(look.start()).append(' ');
        java.util.regex.Matcher back = java.util.regex.Pattern.compile("(.)\\1").matcher("abccd");
        out.append(back.find()).append(back.group()).append(' ');
        java.util.regex.Matcher ahead = java.util.regex.Pattern.compile("\\d+(?=원)").matcher("30달러 500원");
        out.append(ahead.find()).append(ahead.group()).append(' ');
        java.util.regex.Matcher opt = java.util.regex.Pattern.compile("(a)|(b)").matcher("b");
        out.append(opt.matches()).append(opt.group(1)).append(opt.start(1)).append(opt.group(2)).append(' ');
        java.util.regex.Matcher emoji = java.util.regex.Pattern.compile("b").matcher("😀b");
        out.append(emoji.find()).append(emoji.start()).append(' ');
        StringBuffer built = new StringBuffer();
        java.util.regex.Matcher each = java.util.regex.Pattern.compile("[aeiou]").matcher("education");
        while (each.find()) {
            each.appendReplacement(built, each.group().toUpperCase());
        }
        out.append(each.appendTail(built)).append(' ');
        out.append("a.b".replaceAll(java.util.regex.Pattern.quote("."), java.util.regex.Matcher.quoteReplacement("$"))).append(' ');
        out.append(java.util.regex.Pattern.compile("^b$", java.util.regex.Pattern.MULTILINE).matcher("a\nb\nc").find()).append(' ');
        try {
            java.util.regex.Pattern.compile("(unclosed");
            out.append("compiled");
        } catch (java.util.regex.PatternSyntaxException e) {
            out.append("syntax");
        }
        try {
            m.group();
            out.append(" group");
        } catch (IllegalStateException e) {
            out.append(" state");
        }
        return out.toString();
    }

    /** 저장해 볼 객체: 여러 종류의 필드, 저장하지 않는 필드, 자기 자신을 가리키는 고리. */
    static class Saved implements java.io.Serializable {
        private static final long serialVersionUID = 1L;
        int number = 7;
        long big = 1L << 40;
        double real = 2.5;
        boolean flag = true;
        char letter = '가';
        String text = "글자";
        transient String skipped = "저장 안 함";
        int[] numbers = {1, 2, 3};
        String[][] table = {{"a"}, {"b", null}};
        java.util.ArrayList<Object> list = new java.util.ArrayList<Object>();
        java.util.HashMap<String, Integer> map = new java.util.HashMap<String, Integer>();
        java.util.TreeMap<String, Long> sorted = new java.util.TreeMap<String, Long>();
        java.util.Stack<java.math.BigDecimal> stack = new java.util.Stack<java.math.BigDecimal>();
        java.math.BigInteger huge = new java.math.BigInteger("-123456789012345678901234567890");
        StringBuilder builder = new StringBuilder("모으는 중");
        Thread.State state = Thread.State.WAITING;
        Object same;
        Saved self;
    }

    /** 저장할 수 없는 것을 쥔 객체. */
    static class Unsavable implements java.io.Serializable {
        Object held = new Object();
    }

    private static String describe(Saved saved) {
        return saved.number + " " + saved.big + " " + saved.real + " " + saved.flag + " "
                + saved.letter + " " + saved.text + " " + saved.skipped + " "
                + java.util.Arrays.toString(saved.numbers) + " "
                + java.util.Arrays.deepToString(saved.table) + " " + saved.list.size() + " "
                + saved.list.get(0) + " " + saved.map.get("둘") + saved.map.size() + " "
                + saved.sorted + " " + saved.stack + " " + saved.stack.peek().scale() + " "
                + saved.huge.multiply(saved.huge) + " " + saved.builder.append('!') + " "
                + saved.state + (saved.state == Thread.State.WAITING) + " "
                + (saved.same == saved.list) + (saved.self == saved)
                + (saved.list.get(1) == saved.list.get(2));
    }

    private static byte[] save(Object first, Object second) throws java.io.IOException {
        java.io.ByteArrayOutputStream bytes = new java.io.ByteArrayOutputStream();
        java.io.ObjectOutputStream out = new java.io.ObjectOutputStream(bytes);
        out.writeInt(42);
        out.writeObject(first);
        out.writeUTF("사이");
        out.writeObject(second);
        out.close();
        return bytes.toByteArray();
    }

    private static Saved sample() {
        Saved saved = new Saved();
        saved.skipped = "바꿈";
        String shared = new String("함께");
        saved.list.add(3.5f);
        saved.list.add(shared);
        saved.list.add(shared);
        saved.map.put("하나", 1);
        saved.map.put("둘", 2);
        saved.sorted.put("나", 2L);
        saved.sorted.put("가", 1L);
        saved.stack.push(new java.math.BigDecimal("1.50"));
        saved.stack.push(new java.math.BigDecimal("-0.0025"));
        saved.same = saved.list;
        saved.self = saved;
        return saved;
    }

    /** 객체를 저장했다가 되살린다: 값, 함께 쓰던 객체, 고리, 저장하지 않는 필드. */
    public static String serialization() throws Exception {
        byte[] bytes = save(sample(), null);
        java.io.ObjectInputStream in =
                new java.io.ObjectInputStream(new java.io.ByteArrayInputStream(bytes));
        StringBuilder out = new StringBuilder();
        out.append(in.readInt()).append(' ');
        out.append(describe((Saved) in.readObject())).append(' ');
        out.append(in.readUTF()).append(' ').append(in.readObject());
        in.close();
        try {
            save(new Unsavable(), null);
            out.append(" saved");
        } catch (java.io.NotSerializableException e) {
            out.append(" ").append(e.getMessage());
        }
        // 길게 이어진 목록도 된다 (깊이 들어가지 않고 하나씩 적는다).
        java.util.LinkedList<Integer> chain = new java.util.LinkedList<Integer>();
        for (int i = 0; i < 20000; i++) {
            chain.add(i);
        }
        in = new java.io.ObjectInputStream(new java.io.ByteArrayInputStream(save(chain, "끝")));
        in.readInt();
        java.util.LinkedList<?> back = (java.util.LinkedList<?>) in.readObject();
        out.append(' ').append(back.size()).append(back.getLast()).append(back.equals(chain));
        return out.toString();
    }

    /**
     * 저장된 내용을 이리저리 망가뜨려 읽어 본다. 어떻게 망가져도 예외로 끝나야 한다
     * (런타임이 멈추면 안 된다). 제대로 읽힌 횟수와 예외가 난 횟수를 돌려준다.
     */
    public static String damagedSerialization(int step) throws Exception {
        byte[] good = save(sample(), "둘째");
        int read = 0;
        int failed = 0;
        for (int at = 0; at < good.length; at += step) {
            for (int kind = 0; kind < 3; kind++) {
                byte[] bad = kind == 0 ? java.util.Arrays.copyOf(good, at) : good.clone();
                if (kind == 1) {
                    bad[at] ^= 0x55;
                } else if (kind == 2) {
                    bad[at] = (byte) 0xff;
                }
                try {
                    java.io.ObjectInputStream in =
                            new java.io.ObjectInputStream(new java.io.ByteArrayInputStream(bad));
                    in.readInt();
                    Object first = in.readObject();
                    if (first instanceof Saved) {
                        describe((Saved) first);
                    }
                    in.readUTF();
                    in.readObject();
                    read++;
                } catch (Exception e) {
                    failed++;
                }
            }
        }
        return read + " " + failed;
    }

    /** Timer: 늦게 맡긴 일이 먼저 끝날 수 있고, 취소한 일은 돌지 않는다. */
    public static String timers() throws InterruptedException {
        final StringBuffer out = new StringBuffer();
        Timer timer = new Timer();
        timer.schedule(new TimerTask() {
            @Override
            public void run() {
                out.append("slow ");
            }
        }, 60);
        timer.schedule(new TimerTask() {
            @Override
            public void run() {
                out.append("fast ");
            }
        }, 20);
        TimerTask never = new TimerTask() {
            @Override
            public void run() {
                out.append("never ");
            }
        };
        timer.schedule(never, 40);
        out.append(never.cancel()).append(' ');
        final int[] ticks = new int[1];
        TimerTask repeat = new TimerTask() {
            @Override
            public void run() {
                if (++ticks[0] == 3) {
                    cancel();
                }
            }
        };
        timer.schedule(repeat, 5, 5);
        Thread.sleep(300);
        timer.cancel();
        try {
            timer.schedule(new TimerTask() {
                @Override
                public void run() {
                }
            }, 1);
            out.append("scheduled");
        } catch (IllegalStateException e) {
            out.append("cancelled");
        }
        return out + " " + ticks[0];
    }

    /** 스레드의 이름과 상태, 두 번 시작하기. */
    public static String threadBasics() throws InterruptedException {
        final String[] inside = new String[1];
        Thread worker = new Thread(new Runnable() {
            @Override
            public void run() {
                inside[0] = Thread.currentThread().getName();
            }
        }, "worker");
        worker.setPriority(7);
        String out = worker.getName() + " " + worker.isAlive() + " " + worker.getPriority();
        worker.start();
        worker.join();
        out += " " + inside[0] + " " + worker.isAlive();
        try {
            worker.start();
            out += " restarted";
        } catch (IllegalThreadStateException e) {
            out += " once";
        }
        // 끝난 스레드는 기다릴 것이 없고, 기한이 있는 기다림은 기한이 지나면 돌아온다.
        worker.join(10);
        Object lock = new Object();
        synchronized (lock) {
            lock.wait(20);
        }
        Thread same = Thread.currentThread();
        return out + " " + (same == Thread.currentThread()) + " " + (same != worker);
    }

    // 아래 셋은 진짜 자바에서는 돌리지 않는다 (끝나지 않거나 프로그램이 죽는다).
    // 메아리가 멈추지 않고 오류로 알려 주는지를 Rust 쪽 테스트가 확인한다.

    /** 스레드 안에서 아무도 받지 않는 예외가 난다. */
    public static void threadCrash() {
        new Thread("crasher") {
            @Override
            public void run() {
                throw new IllegalStateException("스레드에서 난 오류");
            }
        }.start();
    }

    /** 아무도 깨워 주지 않는 기다림. */
    public static void waitForever() throws InterruptedException {
        Object lock = new Object();
        synchronized (lock) {
            lock.wait();
        }
    }

    /** 두 스레드가 서로 쥔 것을 기다린다. */
    public static void deadlock() throws InterruptedException {
        final Object first = new Object();
        final Object second = new Object();
        synchronized (second) {
            new Thread() {
                @Override
                public void run() {
                    synchronized (first) {
                        synchronized (second) {
                            sharedCount++;
                        }
                    }
                }
            }.start();
            Thread.sleep(20);
            synchronized (first) {
                sharedCount++;
            }
        }
    }

    // ---- 쓰레기 수집 ----
    // 아래는 Rust 쪽 테스트가 부르고, 사이사이에 쓰레기 수집을 시킨다.

    static class Node {
        final int value;
        final Node next;

        Node(int value, Node next) {
            this.value = value;
            this.next = next;
        }
    }

    static volatile String churnResult;
    static Node kept;

    /**
     * 스레드 하나가 객체를 아주 많이 만들고 대부분 버린다. 버리지 않은 것(100개마다 하나)은
     * 스레드의 지역 변수만 쥐고 있다가, 끝날 때 합을 내고 static 필드에 넘긴다.
     */
    public static void churnStart(final int count) {
        churnResult = null;
        kept = null;
        new Thread("churn") {
            @Override
            public void run() {
                Node survivors = null;
                long thrown = 0;
                for (int n = 0; n < count; n++) {
                    Node node = new Node(n, null);
                    String text = "n" + n;
                    thrown += text.length() + node.value % 3;
                    if (n % 100 == 0) {
                        survivors = new Node(n, survivors);
                    }
                }
                long sum = 0;
                int length = 0;
                for (Node node = survivors; node != null; node = node.next) {
                    sum += node.value;
                    length++;
                }
                kept = survivors;
                churnResult = length + " " + sum + " " + thrown;
            }
        }.start();
    }

    static String churnResult() {
        return churnResult;
    }

    /** churnStart가 남긴 것이 그대로인지 다시 센다. 그리고 놓아준다. */
    static String churnRelease() {
        long sum = 0;
        for (Node node = kept; node != null; node = node.next) {
            sum += node.value;
        }
        kept = null;
        return String.valueOf(sum);
    }

    /** 스레드 `count`개를 차례로 만들어 끝까지 돌린다. 합을 돌려준다. */
    public static String spawnBatch(int count) throws InterruptedException {
        final int[] sum = new int[1];
        final ThreadLocal<int[]> local = new ThreadLocal<int[]>();
        for (int i = 0; i < count; i++) {
            final int index = i;
            Thread thread = new Thread() {
                @Override
                public void run() {
                    local.set(new int[] {index});
                    sum[0] += local.get()[0];
                }
            };
            thread.start();
            thread.join();
        }
        return String.valueOf(sum[0]);
    }

    /** System.out과 System.err에 쓴다. 결과는 Rust 쪽 테스트가 확인한다. */
    public static void sayHello() {
        System.out.println("안녕, 메아리");
        System.out.printf("%d번째%n", 2);
        System.err.println("오류 쪽");
        System.out.print("줄바꿈 없음");
    }

    // ---- 동시에 돌리는 부품 (java.util.concurrent) ----

    static class Updated {
        volatile int count;
        volatile String label = "a";
        volatile long total;
    }

    public static String concurrentAtomics() throws InterruptedException {
        StringBuilder out = new StringBuilder();
        final java.util.concurrent.atomic.AtomicInteger counter =
                new java.util.concurrent.atomic.AtomicInteger();
        final java.util.concurrent.atomic.AtomicLong sum =
                new java.util.concurrent.atomic.AtomicLong(5);
        Thread[] threads = new Thread[4];
        for (int i = 0; i < threads.length; i++) {
            final int step = i + 1;
            threads[i] = new Thread() {
                @Override
                public void run() {
                    for (int n = 0; n < 1000; n++) {
                        counter.incrementAndGet();
                        sum.addAndGet(step);
                        if (n % 100 == 0) Thread.yield();
                    }
                }
            };
        }
        for (Thread thread : threads) thread.start();
        for (Thread thread : threads) thread.join();
        out.append(counter.get()).append(' ').append(sum.get()).append(' ');
        out.append(counter.compareAndSet(4000, 7)).append(counter.compareAndSet(4000, 8))
                .append(counter.getAndAdd(3)).append(counter.getAndSet(1)).append(counter)
                .append(' ');
        java.util.concurrent.atomic.AtomicBoolean flag =
                new java.util.concurrent.atomic.AtomicBoolean();
        out.append(flag.compareAndSet(false, true)).append(flag.getAndSet(false)).append(flag)
                .append(' ');
        java.util.concurrent.atomic.AtomicReference<String> ref =
                new java.util.concurrent.atomic.AtomicReference<String>("x");
        String other = new String("x");
        out.append(ref.compareAndSet(other, "y")).append(ref.compareAndSet("x", "y"))
                .append(ref.get()).append(ref.getAndSet("z")).append(ref).append(' ');
        java.util.concurrent.atomic.AtomicIntegerArray array =
                new java.util.concurrent.atomic.AtomicIntegerArray(3);
        array.set(1, 5);
        array.incrementAndGet(1);
        array.compareAndSet(2, 0, 9);
        out.append(array).append(array.length()).append(' ');
        java.util.concurrent.atomic.AtomicLongArray longs =
                new java.util.concurrent.atomic.AtomicLongArray(new long[] {1L << 40, 2});
        longs.addAndGet(0, 1);
        out.append(longs).append(' ');
        java.util.concurrent.atomic.AtomicReferenceArray<String> refs =
                new java.util.concurrent.atomic.AtomicReferenceArray<String>(2);
        refs.set(0, "p");
        out.append(refs.compareAndSet(1, null, "q")).append(refs).append(' ');
        Updated target = new Updated();
        java.util.concurrent.atomic.AtomicIntegerFieldUpdater<Updated> ints =
                java.util.concurrent.atomic.AtomicIntegerFieldUpdater.newUpdater(
                        Updated.class, "count");
        java.util.concurrent.atomic.AtomicReferenceFieldUpdater<Updated, String> labels =
                java.util.concurrent.atomic.AtomicReferenceFieldUpdater.newUpdater(
                        Updated.class, String.class, "label");
        java.util.concurrent.atomic.AtomicLongFieldUpdater<Updated> totals =
                java.util.concurrent.atomic.AtomicLongFieldUpdater.newUpdater(
                        Updated.class, "total");
        ints.incrementAndGet(target);
        ints.addAndGet(target, 10);
        out.append(labels.compareAndSet(target, "a", "b")).append(totals.addAndGet(target, 1L << 33));
        out.append(target.count).append(target.label).append(target.total).append(' ');
        java.util.concurrent.atomic.AtomicStampedReference<String> stamped =
                new java.util.concurrent.atomic.AtomicStampedReference<String>("s", 1);
        out.append(stamped.compareAndSet("s", "t", 1, 2)).append(stamped.getReference())
                .append(stamped.getStamp());
        return out.toString();
    }

    public static String concurrentLocks() throws Exception {
        final StringBuilder out = new StringBuilder();
        final java.util.concurrent.locks.ReentrantLock lock =
                new java.util.concurrent.locks.ReentrantLock();
        final java.util.concurrent.locks.Condition notEmpty = lock.newCondition();
        final java.util.ArrayList<Integer> box = new java.util.ArrayList<Integer>();
        final int[] taken = new int[1];
        Thread consumer = new Thread() {
            @Override
            public void run() {
                for (int n = 0; n < 5; n++) {
                    lock.lock();
                    try {
                        while (box.isEmpty()) {
                            notEmpty.awaitUninterruptibly();
                        }
                        taken[0] += box.remove(0);
                    } finally {
                        lock.unlock();
                    }
                }
            }
        };
        consumer.start();
        for (int n = 1; n <= 5; n++) {
            lock.lock();
            try {
                box.add(n * n);
                notEmpty.signal();
            } finally {
                lock.unlock();
            }
            Thread.yield();
        }
        consumer.join();
        out.append(taken[0]).append(' ');
        lock.lock();
        lock.lock();
        out.append(lock.getHoldCount()).append(lock.isHeldByCurrentThread());
        final boolean[] got = new boolean[2];
        Thread other = new Thread() {
            @Override
            public void run() {
                got[0] = lock.tryLock();
                try {
                    got[1] = lock.tryLock(20, java.util.concurrent.TimeUnit.MILLISECONDS);
                } catch (InterruptedException e) {
                    got[1] = true;
                }
            }
        };
        other.start();
        other.join();
        lock.unlock();
        lock.unlock();
        out.append(got[0]).append(got[1]).append(lock.isLocked()).append(' ');
        try {
            lock.unlock();
        } catch (IllegalMonitorStateException e) {
            out.append("not owner ");
        }

        final java.util.concurrent.CountDownLatch latch =
                new java.util.concurrent.CountDownLatch(3);
        final java.util.concurrent.Semaphore permits = new java.util.concurrent.Semaphore(2);
        final java.util.concurrent.atomic.AtomicInteger most =
                new java.util.concurrent.atomic.AtomicInteger();
        final java.util.concurrent.atomic.AtomicInteger inside =
                new java.util.concurrent.atomic.AtomicInteger();
        for (int i = 0; i < 3; i++) {
            new Thread() {
                @Override
                public void run() {
                    permits.acquireUninterruptibly();
                    int now = inside.incrementAndGet();
                    if (now > most.get()) most.set(now);
                    Thread.yield();
                    inside.decrementAndGet();
                    permits.release();
                    latch.countDown();
                }
            }.start();
        }
        out.append(latch.await(5, java.util.concurrent.TimeUnit.SECONDS)).append(latch.getCount())
                .append(most.get() <= 2).append(permits.availablePermits()).append(' ');
        out.append(new java.util.concurrent.CountDownLatch(1)
                .await(10, java.util.concurrent.TimeUnit.MILLISECONDS)).append(' ');

        final java.util.concurrent.locks.ReentrantReadWriteLock rw =
                new java.util.concurrent.locks.ReentrantReadWriteLock();
        rw.readLock().lock();
        rw.readLock().lock();
        out.append(rw.getReadLockCount()).append(rw.writeLock().tryLock());
        rw.readLock().unlock();
        rw.readLock().unlock();
        out.append(rw.writeLock().tryLock()).append(rw.isWriteLocked());
        rw.writeLock().unlock();
        out.append(' ');

        final java.util.concurrent.CyclicBarrier barrier =
                new java.util.concurrent.CyclicBarrier(2, new Runnable() {
                    @Override
                    public void run() {
                        out.append("together ");
                    }
                });
        Thread partner = new Thread() {
            @Override
            public void run() {
                try {
                    barrier.await();
                } catch (Exception e) {
                    out.append(e);
                }
            }
        };
        partner.start();
        barrier.await();
        partner.join();
        out.append(barrier.getNumberWaiting());
        return out.toString();
    }

    public static String concurrentExecutors() throws Exception {
        StringBuilder out = new StringBuilder();
        java.util.concurrent.ExecutorService pool =
                java.util.concurrent.Executors.newFixedThreadPool(3);
        java.util.ArrayList<java.util.concurrent.Future<Integer>> futures =
                new java.util.ArrayList<java.util.concurrent.Future<Integer>>();
        for (int i = 1; i <= 6; i++) {
            final int n = i;
            futures.add(pool.submit(new java.util.concurrent.Callable<Integer>() {
                @Override
                public Integer call() throws Exception {
                    Thread.sleep(n % 3);
                    return n * n;
                }
            }));
        }
        int total = 0;
        for (java.util.concurrent.Future<Integer> future : futures) total += future.get();
        out.append(total).append(' ');
        java.util.concurrent.Future<String> failing =
                pool.submit(new java.util.concurrent.Callable<String>() {
                    @Override
                    public String call() {
                        throw new IllegalStateException("boom");
                    }
                });
        try {
            failing.get();
        } catch (java.util.concurrent.ExecutionException e) {
            out.append(e.getCause().getMessage()).append(failing.isDone()).append(' ');
        }
        java.util.concurrent.Future<?> slow = pool.submit(new Runnable() {
            @Override
            public void run() {
                try {
                    Thread.sleep(60000);
                } catch (InterruptedException e) {
                    // 취소되면 끝난다.
                }
            }
        });
        try {
            slow.get(10, java.util.concurrent.TimeUnit.MILLISECONDS);
        } catch (java.util.concurrent.TimeoutException e) {
            out.append("timeout ");
        }
        out.append(slow.cancel(true)).append(slow.isCancelled());
        try {
            slow.get();
        } catch (java.util.concurrent.CancellationException e) {
            out.append(" cancelled ");
        }
        java.util.ArrayList<java.util.concurrent.Callable<String>> calls =
                new java.util.ArrayList<java.util.concurrent.Callable<String>>();
        for (final String word : new String[] {"a", "b", "c"}) {
            calls.add(new java.util.concurrent.Callable<String>() {
                @Override
                public String call() {
                    return word + word;
                }
            });
        }
        for (java.util.concurrent.Future<String> done : pool.invokeAll(calls)) {
            out.append(done.get());
        }
        out.append(pool.invokeAny(calls).length()).append(' ');
        pool.shutdown();
        out.append(pool.awaitTermination(5, java.util.concurrent.TimeUnit.SECONDS))
                .append(pool.isTerminated());
        try {
            pool.execute(new Runnable() {
                @Override
                public void run() {
                }
            });
        } catch (java.util.concurrent.RejectedExecutionException e) {
            out.append(" rejected ");
        }

        final StringBuffer order = new StringBuffer();
        java.util.concurrent.ExecutorService single =
                java.util.concurrent.Executors.newSingleThreadExecutor();
        for (int i = 0; i < 5; i++) {
            final int n = i;
            single.execute(new Runnable() {
                @Override
                public void run() {
                    order.append(n);
                }
            });
        }
        single.shutdown();
        single.awaitTermination(5, java.util.concurrent.TimeUnit.SECONDS);
        out.append(order).append(' ');

        final StringBuffer timed = new StringBuffer();
        java.util.concurrent.ScheduledExecutorService scheduler =
                java.util.concurrent.Executors.newScheduledThreadPool(1);
        int[] delays = {60, 20, 40};
        for (final int delay : delays) {
            scheduler.schedule(new Runnable() {
                @Override
                public void run() {
                    timed.append(delay).append(',');
                }
            }, delay, java.util.concurrent.TimeUnit.MILLISECONDS);
        }
        java.util.concurrent.ScheduledFuture<Integer> answer =
                scheduler.schedule(new java.util.concurrent.Callable<Integer>() {
                    @Override
                    public Integer call() {
                        return 42;
                    }
                }, 80, java.util.concurrent.TimeUnit.MILLISECONDS);
        out.append(answer.get()).append(' ').append(timed).append(' ');
        final int[] ticks = new int[1];
        final java.util.concurrent.CountDownLatch three = new java.util.concurrent.CountDownLatch(3);
        java.util.concurrent.ScheduledFuture<?> ticking =
                scheduler.scheduleAtFixedRate(new Runnable() {
                    @Override
                    public void run() {
                        ticks[0]++;
                        three.countDown();
                    }
                }, 0, 10, java.util.concurrent.TimeUnit.MILLISECONDS);
        three.await();
        ticking.cancel(false);
        out.append(ticks[0] >= 3).append(scheduler.shutdownNow().size());

        java.util.concurrent.FutureTask<String> task =
                new java.util.concurrent.FutureTask<String>(new java.util.concurrent.Callable<String>() {
                    @Override
                    public String call() {
                        return "ran";
                    }
                });
        out.append(' ').append(task.isDone());
        task.run();
        out.append(task.get()).append(task.isDone());

        java.util.concurrent.ExecutorService cached =
                java.util.concurrent.Executors.newCachedThreadPool();
        java.util.concurrent.CompletionService<Integer> completion =
                new java.util.concurrent.ExecutorCompletionService<Integer>(cached);
        for (int i = 1; i <= 3; i++) {
            final int n = i;
            completion.submit(new java.util.concurrent.Callable<Integer>() {
                @Override
                public Integer call() throws Exception {
                    Thread.sleep(40 - n * 10);
                    return n;
                }
            });
        }
        out.append(' ');
        for (int i = 0; i < 3; i++) out.append(completion.take().get());
        cached.shutdown();
        return out.toString();
    }

    public static String concurrentCollections() throws Exception {
        StringBuilder out = new StringBuilder();
        final java.util.concurrent.ConcurrentHashMap<String, Integer> map =
                new java.util.concurrent.ConcurrentHashMap<String, Integer>();
        Thread[] threads = new Thread[3];
        for (int i = 0; i < threads.length; i++) {
            final int id = i;
            threads[i] = new Thread() {
                @Override
                public void run() {
                    for (int n = 0; n < 300; n++) {
                        map.put("k" + (n * 3 + id), n);
                        String shared = "s" + (n % 7);
                        while (true) {
                            Integer old = map.get(shared);
                            if (old == null ? map.putIfAbsent(shared, 1) == null
                                    : map.replace(shared, old, old + 1)) {
                                break;
                            }
                        }
                        if (n % 50 == 0) Thread.yield();
                    }
                }
            };
        }
        for (Thread thread : threads) thread.start();
        for (Thread thread : threads) thread.join();
        int shared = 0;
        for (int i = 0; i < 7; i++) shared += map.get("s" + i);
        out.append(map.size()).append(' ').append(shared).append(' ')
                .append(map.get("k899")).append(map.containsKey("k900"))
                .append(map.remove("k0", 5)).append(map.remove("k0", 0))
                .append(map.putIfAbsent("k1", 99)).append(map.replace("nope", 1)).append(' ');
        int keys = 0;
        for (java.util.Map.Entry<String, Integer> entry : map.entrySet()) {
            if (entry.getKey().startsWith("k")) keys++;
        }
        out.append(keys).append(map.isEmpty());
        map.clear();
        out.append(map.size()).append(' ');

        java.util.concurrent.CopyOnWriteArrayList<String> list =
                new java.util.concurrent.CopyOnWriteArrayList<String>(
                        java.util.Arrays.asList("a", "b", "c"));
        for (String item : list) {
            if (item.equals("b")) list.add("d");
            out.append(item);
        }
        out.append(list).append(list.addIfAbsent("a")).append(list.addIfAbsent("e")).append(' ');
        java.util.concurrent.CopyOnWriteArraySet<Integer> set =
                new java.util.concurrent.CopyOnWriteArraySet<Integer>();
        out.append(set.add(1)).append(set.add(1)).append(set.size()).append(' ');

        java.util.concurrent.ConcurrentLinkedQueue<Integer> linked =
                new java.util.concurrent.ConcurrentLinkedQueue<Integer>();
        for (int i = 0; i < 5; i++) linked.offer(i);
        out.append(linked.poll()).append(linked.peek()).append(linked.remove(3)).append(linked)
                .append(linked.size()).append(' ');
        java.util.concurrent.ConcurrentLinkedDeque<String> deque =
                new java.util.concurrent.ConcurrentLinkedDeque<String>();
        deque.addFirst("m");
        deque.addLast("n");
        deque.addFirst("l");
        out.append(deque.pollLast()).append(deque).append(' ');

        final java.util.concurrent.LinkedBlockingQueue<Integer> queue =
                new java.util.concurrent.LinkedBlockingQueue<Integer>(2);
        final int[] received = new int[1];
        Thread taker = new Thread() {
            @Override
            public void run() {
                try {
                    while (true) {
                        int value = queue.take();
                        if (value < 0) return;
                        received[0] += value;
                    }
                } catch (InterruptedException e) {
                    received[0] = -1;
                }
            }
        };
        taker.start();
        for (int i = 1; i <= 20; i++) queue.put(i);
        queue.put(-1);
        taker.join();
        out.append(received[0]).append(queue.poll(5, java.util.concurrent.TimeUnit.MILLISECONDS))
                .append(' ');
        java.util.concurrent.ArrayBlockingQueue<String> bounded =
                new java.util.concurrent.ArrayBlockingQueue<String>(2);
        out.append(bounded.offer("x")).append(bounded.offer("y")).append(bounded.offer("z"))
                .append(bounded.offer("z", 5, java.util.concurrent.TimeUnit.MILLISECONDS))
                .append(bounded.remainingCapacity()).append(bounded).append(' ');
        java.util.concurrent.PriorityBlockingQueue<Integer> priority =
                new java.util.concurrent.PriorityBlockingQueue<Integer>();
        for (int value : new int[] {5, 1, 4, 2}) priority.add(value);
        out.append(priority.take()).append(priority.take()).append(priority.size()).append(' ');
        java.util.concurrent.LinkedBlockingDeque<Integer> both =
                new java.util.concurrent.LinkedBlockingDeque<Integer>();
        both.putFirst(1);
        both.putLast(2);
        both.putFirst(0);
        out.append(both.takeLast()).append(both).append(' ');
        java.util.concurrent.ConcurrentSkipListMap<String, Integer> sorted =
                new java.util.concurrent.ConcurrentSkipListMap<String, Integer>();
        for (String word : new String[] {"pear", "apple", "kiwi", "fig"}) {
            sorted.put(word, word.length());
        }
        out.append(sorted).append(sorted.firstKey()).append(sorted.headMap("g"))
                .append(sorted.ceilingKey("g")).append(sorted.descendingMap().firstKey())
                .append(' ');
        java.util.concurrent.ConcurrentSkipListSet<Integer> numbers =
                new java.util.concurrent.ConcurrentSkipListSet<Integer>(
                        java.util.Arrays.asList(5, 3, 9, 1));
        out.append(numbers).append(numbers.higher(3)).append(numbers.pollFirst()).append(' ');
        final java.util.concurrent.SynchronousQueue<String> handoff =
                new java.util.concurrent.SynchronousQueue<String>();
        Thread giver = new Thread() {
            @Override
            public void run() {
                try {
                    handoff.put("gift");
                } catch (InterruptedException e) {
                    // 끝.
                }
            }
        };
        giver.start();
        out.append(handoff.take()).append(handoff.offer("nobody")).append(' ');
        giver.join();

        java.util.concurrent.TimeUnit seconds = java.util.concurrent.TimeUnit.SECONDS;
        out.append(seconds.toMillis(3)).append(',')
                .append(java.util.concurrent.TimeUnit.MILLISECONDS.toSeconds(3999)).append(',')
                .append(java.util.concurrent.TimeUnit.NANOSECONDS.convert(2, seconds)).append(',')
                .append(java.util.concurrent.TimeUnit.DAYS.toHours(2)).append(',')
                .append(java.util.concurrent.TimeUnit.MICROSECONDS.toNanos(Long.MAX_VALUE))
                .append(',').append(java.util.concurrent.TimeUnit.valueOf("MINUTES").toSeconds(2));
        java.util.concurrent.ThreadLocalRandom random =
                java.util.concurrent.ThreadLocalRandom.current();
        int picked = random.nextInt(10, 20);
        out.append(' ').append(picked >= 10 && picked < 20);
        return out.toString();
    }

    // ---- 약한 참조 (java.lang.ref). 수집이 언제 도는지에 기대지 않는 것만 본다 ----

    public static String weakReferences() throws Exception {
        StringBuilder out = new StringBuilder();
        Object held = new Object();
        String text = new String("kept");
        java.lang.ref.ReferenceQueue<Object> queue = new java.lang.ref.ReferenceQueue<Object>();
        java.lang.ref.WeakReference<Object> weak = new java.lang.ref.WeakReference<Object>(held);
        java.lang.ref.WeakReference<Object> queued =
                new java.lang.ref.WeakReference<Object>(text, queue);
        out.append(weak.get() == held).append(queued.get() == text).append(queue.poll() == null)
                .append(weak.isEnqueued()).append(weak.enqueue()).append(' ');
        out.append(queued.enqueue()).append(queued.isEnqueued()).append(queued.enqueue())
                .append(queue.poll() == queued).append(queue.poll() == null)
                .append(' ');
        weak.clear();
        out.append(weak.get()).append(queue.remove(5) == null).append(' ');
        java.lang.ref.SoftReference<String> soft = new java.lang.ref.SoftReference<String>(text);
        java.lang.ref.PhantomReference<String> phantom =
                new java.lang.ref.PhantomReference<String>(text, new java.lang.ref.ReferenceQueue<String>());
        out.append(soft.get()).append(phantom.get()).append(' ');
        soft.clear();
        out.append(soft.get()).append(' ');

        java.util.WeakHashMap<Object, String> map = new java.util.WeakHashMap<Object, String>();
        Object[] keys = new Object[5];
        for (int i = 0; i < keys.length; i++) {
            keys[i] = new Integer(1000 + i);
            map.put(keys[i], "v" + i);
        }
        map.put(null, "none");
        out.append(map.size()).append(map.get(keys[3])).append(map.get(new Integer(1003)))
                .append(map.get(null)).append(map.containsKey(keys[0])).append(map.remove(keys[1]))
                .append(map.containsValue("v1")).append(map.size()).append(' ');
        int seen = 0;
        for (java.util.Map.Entry<Object, String> entry : map.entrySet()) {
            if (entry.getValue().startsWith("v")) seen++;
        }
        out.append(seen);
        map.clear();
        out.append(map.isEmpty()).append(keys.length);
        return out.toString();
    }

    // 아래 둘은 수집이 도는 때에 기대므로 진짜 자바와 비교하지 않는다 (글을 돌려주지 않아서
    // 검사 목록에 들지 않는다). 메아리의 테스트가 사이에 수집을 돌리고 부른다.
    static java.lang.ref.WeakReference<Object> weakDropped;
    static java.lang.ref.WeakReference<Object> weakKept;
    static java.lang.ref.SoftReference<Object> softDropped;
    static java.lang.ref.PhantomReference<Object> phantomDropped;
    static java.lang.ref.ReferenceQueue<Object> weakQueue;
    static java.util.WeakHashMap<Object, String> weakMap;
    static Object weakHeld;

    public static void weakSetup() {
        weakQueue = new java.lang.ref.ReferenceQueue<Object>();
        weakHeld = new int[] {1, 2, 3};
        weakDropped = new java.lang.ref.WeakReference<Object>(new int[100], weakQueue);
        weakKept = new java.lang.ref.WeakReference<Object>(weakHeld, weakQueue);
        softDropped = new java.lang.ref.SoftReference<Object>(new int[100]);
        phantomDropped = new java.lang.ref.PhantomReference<Object>(new int[100], weakQueue);
        weakMap = new java.util.WeakHashMap<Object, String>();
        weakMap.put(weakHeld, "held");
        for (int i = 0; i < 10; i++) {
            weakMap.put(new Integer(5000 + i), "gone" + i);
        }
    }

    /** 맞는 것마다 비트 하나. 모두 맞으면 255. */
    public static int weakReport() {
        int bits = 0;
        if (weakDropped.get() == null) bits |= 1;
        if (weakKept.get() == weakHeld) bits |= 2;
        if (softDropped.get() != null) bits |= 4;
        java.lang.ref.Reference<?> first = weakQueue.poll();
        java.lang.ref.Reference<?> second = weakQueue.poll();
        boolean both = (first == weakDropped && second == phantomDropped)
                || (first == phantomDropped && second == weakDropped);
        if (both) bits |= 8;
        if (weakQueue.poll() == null) bits |= 16;
        if (weakMap.size() == 1) bits |= 32;
        if ("held".equals(weakMap.get(weakHeld))) bits |= 64;
        if (!weakDropped.isEnqueued() && !weakKept.isEnqueued()) bits |= 128;
        return bits;
    }

    // 리플렉션의 생성자와 메서드 목록, 꾸러미 이름, 검사합, 같은 객체로만 가리는 표, 보안용 난수.
    static class Built {
        final String made;

        public Built() {
            made = "빈";
        }

        public Built(String text, int times) {
            StringBuilder out = new StringBuilder();
            for (int i = 0; i < times; i++) out.append(text);
            made = out.toString();
        }

        public Built(boolean fail) {
            throw new IllegalStateException("만들지 못함");
        }

        private int hidden(int a, long b) {
            return a + (int) b;
        }

        public String shown() {
            return made;
        }

        static void helper() {
        }
    }

    public static String reflectionAndChecksums() throws Exception {
        StringBuilder out = new StringBuilder();
        Class<?> type = Built.class;
        out.append(((Built) type.getConstructor().newInstance()).made);
        java.lang.reflect.Constructor<?> two = type.getConstructor(String.class, int.class);
        out.append(' ').append(((Built) two.newInstance("ab", 3)).made);
        out.append(' ').append(two.getParameterTypes().length)
                .append(two.getParameterTypes()[1]).append(two.getDeclaringClass() == type);
        try {
            type.getConstructor(boolean.class).newInstance(true);
            out.append(" 만들어짐");
        } catch (java.lang.reflect.InvocationTargetException e) {
            out.append(' ').append(e.getCause().getClass().getSimpleName())
                    .append(':').append(e.getCause().getMessage());
        }
        try {
            type.getConstructor(double.class);
            out.append(" 있음");
        } catch (NoSuchMethodException e) {
            out.append(" 없음");
        }
        out.append(' ').append(type.getDeclaredConstructors().length);

        java.util.TreeSet<String> names = new java.util.TreeSet<String>();
        for (java.lang.reflect.Method method : type.getDeclaredMethods()) {
            if (method.isSynthetic()) continue;
            names.add(method.getName() + method.getParameterTypes().length
                    + (java.lang.reflect.Modifier.isStatic(method.getModifiers()) ? "s" : "")
                    + (java.lang.reflect.Modifier.isPrivate(method.getModifiers()) ? "p" : ""));
        }
        out.append('|').append(names);
        java.lang.reflect.Method hidden =
                type.getDeclaredMethod("hidden", int.class, long.class);
        hidden.setAccessible(true);
        out.append(' ').append(hidden.invoke(new Built(), 4, 5L))
                .append(hidden.getReturnType());
        boolean inherited = false;
        for (java.lang.reflect.Method method : type.getMethods()) {
            if (method.getName().equals("hashCode")) inherited = true;
        }
        out.append(' ').append(inherited);
        out.append(' ').append(type.getPackage().getName());
        out.append(' ').append(type.getCanonicalName());
        out.append(' ').append(int[][].class.getCanonicalName());
        out.append(' ').append(java.util.Map.Entry.class.getCanonicalName());

        byte[] data = new byte[300];
        for (int i = 0; i < data.length; i++) data[i] = (byte) (i * 7 + 3);
        java.util.zip.CRC32 crc = new java.util.zip.CRC32();
        out.append('|').append(crc.getValue());
        crc.update(data);
        out.append(' ').append(Long.toHexString(crc.getValue()));
        crc.update(data, 10, 50);
        crc.update(65);
        out.append(' ').append(Long.toHexString(crc.getValue()));
        crc.reset();
        crc.update("123456789".getBytes("US-ASCII"));
        out.append(' ').append(Long.toHexString(crc.getValue()));
        java.util.zip.Adler32 adler = new java.util.zip.Adler32();
        out.append(' ').append(adler.getValue());
        adler.update(data);
        adler.update(data, 5, 200);
        adler.update(200);
        out.append(' ').append(Long.toHexString(adler.getValue()));
        java.util.zip.Checksum sum = adler;
        sum.reset();
        sum.update("Wikipedia".getBytes("US-ASCII"), 0, 9);
        out.append(' ').append(Long.toHexString(sum.getValue()));

        java.util.IdentityHashMap<String, Integer> same =
                new java.util.IdentityHashMap<String, Integer>();
        String first = new String("열쇠");
        String second = new String("열쇠");
        same.put(first, 1);
        same.put(second, 2);
        same.put(first, 3);
        out.append('|').append(same.size()).append(same.get(first)).append(same.get(second))
                .append(same.get(new String("열쇠"))).append(same.containsKey(second));
        same.remove(first);
        out.append(same.size());

        java.security.SecureRandom random = new java.security.SecureRandom();
        byte[] bytes = new byte[64];
        random.nextBytes(bytes);
        int zeros = 0;
        for (byte b : bytes) if (b == 0) zeros++;
        int bounded = random.nextInt(10);
        out.append('|').append(zeros < 16).append(bounded >= 0 && bounded < 10);
        byte[] again = new byte[64];
        random.nextBytes(again);
        out.append(!Arrays.equals(bytes, again));
        return out.toString();
    }

    /** 요즘 자바가 Map·List·Comparator 등에 덧붙인 메서드와 Optional. */
    public static String newerCollectionMethods() {
        StringBuilder out = new StringBuilder();
        Map<String, Integer> map = new java.util.TreeMap<String, Integer>();
        out.append(map.putIfAbsent("a", 1)).append(map.putIfAbsent("a", 2));
        out.append(map.getOrDefault("b", 7)).append(map.getOrDefault("a", 7));
        out.append(map.computeIfAbsent("b", key -> key.length() + 9));
        out.append(map.computeIfPresent("b", (key, old) -> old + 1));
        out.append(map.computeIfPresent("zz", (key, old) -> old + 1));
        out.append(map.compute("c", (key, old) -> old == null ? 100 : old + 1));
        out.append(map.compute("c", (key, old) -> old == null ? 100 : old + 1));
        out.append(map.merge("c", 5, (x, y) -> x * y)).append(map.merge("d", 5, (x, y) -> x * y));
        out.append(map.merge("d", 5, (x, y) -> null)).append(map.containsKey("d"));
        out.append(map.remove("a", 2)).append(map.remove("a", 1));
        out.append(map.replace("b", 40)).append(map.replace("nope", 40));
        out.append(map.replace("b", 40, 41)).append(map.replace("b", 40, 42));
        map.replaceAll((key, value) -> value + key.length());
        final StringBuilder seen = new StringBuilder();
        map.forEach((key, value) -> seen.append(key).append('=').append(value).append(','));
        out.append(' ').append(seen).append(map);

        List<String> list = new ArrayList<String>(Arrays.asList("pear", "fig", "apple", "kiwi"));
        out.append(' ').append(list.removeIf(word -> word.length() == 3));
        list.replaceAll(word -> word.toUpperCase(java.util.Locale.ROOT));
        list.sort(java.util.Comparator.comparing(String::length));
        out.append(list);
        list.sort(java.util.Comparator.<String>naturalOrder().reversed());
        out.append(list);
        list.sort(java.util.Comparator.comparingInt((String word) -> word.charAt(1))
                .thenComparing(java.util.Comparator.<String>reverseOrder()));
        out.append(list);
        final StringBuilder each = new StringBuilder();
        list.forEach(word -> each.append(word.charAt(0)));
        java.util.Iterator<String> rest = list.iterator();
        rest.next();
        rest.forEachRemaining(word -> each.append(word.length()));
        out.append(each);

        java.util.Optional<String> some = java.util.Optional.of("값");
        java.util.Optional<String> none = java.util.Optional.empty();
        out.append(' ').append(some.isPresent()).append(none.isPresent()).append(some.get());
        out.append(none.orElse("없음")).append(some.map(text -> text + "!").orElse("?"));
        out.append(java.util.Optional.ofNullable((String) null).isPresent());
        out.append(some.filter(text -> text.isEmpty()).isPresent()).append(some).append(none);
        try {
            none.get();
        } catch (java.util.NoSuchElementException e) {
            out.append(" 비었음");
        }
        out.append(Integer.compareUnsigned(-1, 1)).append(Integer.toUnsignedLong(-1));
        out.append(Integer.divideUnsigned(-2, 3)).append(Long.compareUnsigned(-1L, 1L));
        out.append(java.util.Objects.isNull(null)).append(java.util.Objects.nonNull(null));
        out.append(Character.getType('a')).append(Character.getType('가'))
                .append(Character.getType('1')).append(Character.getType(' '));
        return out.toString();
    }

    /** 새 방식의 날짜·시각 (java.time). 이 컴퓨터의 시간대와 지금 시각에는 기대지 않는다. */
    public static String javaTime() {
        StringBuilder out = new StringBuilder();
        java.time.LocalDate date = java.time.LocalDate.of(2024, 1, 31);
        out.append(date).append(' ').append(date.plusMonths(1)).append(' ')
                .append(date.plusDays(30)).append(' ').append(date.minusYears(24).plusDays(29))
                .append(' ').append(date.getDayOfWeek()).append(date.getDayOfYear())
                .append(date.isLeapYear()).append(date.lengthOfMonth())
                .append(date.toEpochDay()).append(java.time.LocalDate.ofEpochDay(-1))
                .append(java.time.LocalDate.ofEpochDay(-719528)).append(date.getMonth())
                .append(date.withDayOfMonth(5).isBefore(date))
                .append(java.time.temporal.ChronoUnit.DAYS.between(
                        java.time.LocalDate.of(1999, 12, 31), date))
                .append(java.time.temporal.ChronoUnit.MONTHS.between(
                        java.time.LocalDate.of(2023, 3, 31), date));
        try {
            java.time.LocalDate.of(2023, 2, 29);
        } catch (java.time.DateTimeException e) {
            out.append(" 없는날");
        }
        java.time.LocalTime time = java.time.LocalTime.of(23, 59, 30);
        out.append(' ').append(time).append(time.plusSeconds(45)).append(time.minusHours(25))
                .append(java.time.LocalTime.of(7, 5)).append(java.time.LocalTime.parse("10:15:30.5"))
                .append(time.toSecondOfDay());
        java.time.LocalDateTime when = java.time.LocalDateTime.of(2024, 2, 28, 23, 30);
        out.append(' ').append(when).append(' ').append(when.plusMinutes(45)).append(' ')
                .append(when.plusHours(-48)).append(' ')
                .append(when.toEpochSecond(java.time.ZoneOffset.UTC)).append(' ')
                .append(java.time.LocalDateTime.parse("2001-02-03T04:05:06").plusNanos(1500000000L))
                .append(java.time.temporal.ChronoUnit.HOURS.between(when, when.plusDays(2)));

        java.time.Duration span = java.time.Duration.ofSeconds(29172).plusMillis(345);
        out.append(' ').append(span).append(span.toMinutes()).append(' ').append(span.toMillis())
                .append(java.time.Duration.ofMillis(-1500)).append(java.time.Duration.ZERO)
                .append(java.time.Duration.ofHours(49)).append(span.negated())
                .append(java.time.Duration.ofMinutes(90).compareTo(java.time.Duration.ofHours(1)))
                .append(java.time.Duration.between(when, when.plusSeconds(61)))
                .append(java.time.Duration.ofSeconds(3, 999999999).multipliedBy(3))
                .append(java.time.Duration.ofSeconds(10).dividedBy(4));

        java.time.Instant instant = java.time.Instant.ofEpochMilli(1700000000123L);
        out.append(' ').append(instant).append(instant.getEpochSecond()).append(instant.getNano())
                .append(instant.plusSeconds(86400).toEpochMilli())
                .append(java.time.Instant.EPOCH).append(java.time.Instant.ofEpochSecond(-1))
                .append(java.time.Instant.parse("2020-02-29T12:00:00Z").toEpochMilli())
                .append(instant.isAfter(java.time.Instant.EPOCH));
        java.time.ZoneId seoul = java.time.ZoneId.of("Asia/Seoul");
        java.time.ZonedDateTime zoned = instant.atZone(seoul);
        out.append(' ').append(zoned).append(zoned.getHour()).append(zoned.getOffset())
                .append(zoned.toInstant().equals(instant))
                .append(zoned.withZoneSameInstant(java.time.ZoneOffset.UTC))
                .append(java.time.ZonedDateTime.of(when, java.time.ZoneOffset.ofHours(-5))
                        .toEpochSecond())
                .append(java.time.ZoneOffset.ofHoursMinutes(5, 30))
                .append(java.time.ZoneOffset.of("-03:30").getTotalSeconds());

        java.time.format.DateTimeFormatter shape = java.time.format.DateTimeFormatter.ofPattern(
                "yyyy/MM/dd HH:mm:ss EEE MMM", java.util.Locale.US);
        out.append(' ').append(when.format(shape)).append('|')
                .append(zoned.format(java.time.format.DateTimeFormatter.ofPattern(
                        "d MMMM yyyy h:mm a", java.util.Locale.US)))
                .append('|').append(java.time.format.DateTimeFormatter.ISO_LOCAL_DATE.format(when))
                .append('|').append(java.time.LocalDate.parse("03.02.2001",
                        java.time.format.DateTimeFormatter.ofPattern("dd.MM.yyyy")))
                .append('|').append(java.time.LocalDateTime.parse("2001-02-03 04:05",
                        java.time.format.DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm")))
                .append('|').append(java.time.DayOfWeek.SUNDAY.plus(1))
                .append(java.time.Month.FEBRUARY.length(true))
                .append(java.time.DayOfWeek.MONDAY.getDisplayName(
                        java.time.format.TextStyle.SHORT, java.util.Locale.US))
                .append(java.time.Month.of(12).getDisplayName(
                        java.time.format.TextStyle.FULL, java.util.Locale.US));
        try {
            java.time.LocalDate.parse("2001-2-3");
        } catch (java.time.format.DateTimeParseException e) {
            out.append(" 못읽음");
        }
        return out.toString();
    }

    // ---- 주석, 제네릭 타입, 동적 대리 객체 ----

    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    @interface Tag {
        String value() default "none";
        int level() default 3;
        Class<?> kind() default Object.class;
        java.util.concurrent.TimeUnit unit() default java.util.concurrent.TimeUnit.SECONDS;
        String[] names() default {};
        int[] sizes() default {1, 2};
    }

    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.RUNTIME)
    @java.lang.annotation.Inherited
    @interface Family {
        String value();
    }

    @java.lang.annotation.Retention(java.lang.annotation.RetentionPolicy.CLASS)
    @interface Hidden {
    }

    @Tag(value = "base", names = {"a", "b"}, kind = String.class)
    @Family("f")
    @Hidden
    static class AnnBase<T extends Comparable<T>> implements Comparable<AnnBase<T>> {
        @Tag(level = 7)
        public java.util.List<String> items;
        public T one;
        public java.util.Map<String, ? extends Number>[] maps;
        public int plain;

        @Tag("m")
        public <U> java.util.List<U> pick(@Tag("p") U first, int n) throws java.io.IOException {
            return null;
        }

        public int compareTo(AnnBase<T> other) {
            return 0;
        }
    }

    static class AnnChild extends AnnBase<String> {
    }

    interface Greeter {
        String greet(String name, int times);

        long count();

        void nothing();
    }

    /** 주석 읽기, 제네릭 타입, 바깥 클래스, 동적 대리 객체. */
    public static String annotationsAndProxies() throws Exception {
        final StringBuilder out = new StringBuilder();
        Tag tag = AnnBase.class.getAnnotation(Tag.class);
        out.append(tag.value()).append(tag.level()).append(tag.kind().getName()).append(tag.unit())
                .append(java.util.Arrays.toString(tag.names()))
                .append(java.util.Arrays.toString(tag.sizes()))
                .append(tag.annotationType() == Tag.class)
                .append(AnnBase.class.isAnnotationPresent(Hidden.class))
                .append(tag.equals(AnnBase.class.getAnnotation(Tag.class)))
                .append(tag.hashCode() == AnnBase.class.getAnnotation(Tag.class).hashCode())
                .append(tag instanceof java.lang.annotation.Annotation);
        out.append(" child:").append(AnnChild.class.getAnnotation(Family.class).value())
                .append(AnnChild.class.getAnnotation(Tag.class))
                .append(AnnChild.class.getDeclaredAnnotations().length)
                .append(AnnChild.class.getAnnotations().length)
                .append(AnnBase.class.getAnnotations().length)
                .append(Tag.class.getMethod("level").getDefaultValue())
                .append(Tag.class.isAnnotation()).append(AnnBase.class.isAnnotation());

        java.lang.reflect.Field items = AnnBase.class.getField("items");
        java.lang.reflect.Field one = AnnBase.class.getField("one");
        out.append(" field:").append(items.getAnnotation(Tag.class).level())
                .append(items.getAnnotation(Tag.class).value())
                .append(items.getDeclaredAnnotations().length)
                .append(one.getAnnotation(Tag.class))
                .append(items.getGenericType()).append('|').append(one.getGenericType())
                .append('|').append(AnnBase.class.getField("maps").getGenericType())
                .append('|').append(AnnBase.class.getField("plain").getGenericType())
                .append(one.getGenericType().equals(AnnBase.class.getTypeParameters()[0]))
                .append(items.getGenericType().equals(items.getGenericType()));
        java.lang.reflect.ParameterizedType listOfString =
                (java.lang.reflect.ParameterizedType) items.getGenericType();
        out.append(listOfString.getRawType() == java.util.List.class)
                .append(listOfString.getActualTypeArguments()[0] == String.class)
                .append(listOfString.getOwnerType());

        java.lang.reflect.Method pick =
                AnnBase.class.getMethod("pick", Object.class, int.class);
        java.lang.annotation.Annotation[][] params = pick.getParameterAnnotations();
        out.append(" method:").append(pick.getAnnotation(Tag.class).value())
                .append(params.length).append(params[0].length).append(params[1].length)
                .append(((Tag) params[0][0]).value())
                .append(pick.getGenericReturnType()).append('|')
                .append(pick.getGenericParameterTypes()[0]).append('|')
                .append(pick.getGenericParameterTypes()[1]).append('|')
                .append(pick.getExceptionTypes()[0].getName())
                .append(pick.getTypeParameters()[0].getName())
                .append(pick.isBridge()).append(pick.isVarArgs())
                .append(pick.getDeclaredAnnotations().length);

        java.lang.reflect.ParameterizedType parent =
                (java.lang.reflect.ParameterizedType) AnnChild.class.getGenericSuperclass();
        java.lang.reflect.TypeVariable<?> t = AnnBase.class.getTypeParameters()[0];
        out.append(" class:").append(parent).append('|')
                .append(parent.getOwnerType() == Cases.class)
                .append(parent.getRawType() == AnnBase.class)
                .append(AnnBase.class.getGenericInterfaces()[0]).append('|')
                .append(AnnBase.class.getGenericSuperclass()).append('|')
                .append(t.getName()).append(t.getBounds()[0])
                .append(t.getGenericDeclaration() == AnnBase.class)
                .append(Cases.class.getTypeParameters().length)
                .append(AnnChild.class.getGenericInterfaces().length);

        Object anonymous = new Object() { };
        out.append(" nest:").append(AnnBase.class.getEnclosingClass() == Cases.class)
                .append(AnnBase.class.getDeclaringClass() == Cases.class)
                .append(Cases.class.getEnclosingClass())
                .append(anonymous.getClass().isAnonymousClass())
                .append(anonymous.getClass().getEnclosingMethod().getName())
                .append(anonymous.getClass().getDeclaringClass())
                .append(anonymous.getClass().getEnclosingClass() == Cases.class)
                .append(AnnBase.class.isMemberClass());

        java.lang.reflect.InvocationHandler handler = new java.lang.reflect.InvocationHandler() {
            public Object invoke(Object proxy, java.lang.reflect.Method method, Object[] args) {
                out.append('<').append(method.getDeclaringClass().getSimpleName()).append('.')
                        .append(method.getName()).append(args == null ? "" : java.util.Arrays.toString(args))
                        .append('>');
                String name = method.getName();
                if (name.equals("greet")) {
                    return "hi " + args[0] + "x" + args[1];
                }
                if (name.equals("count")) {
                    return Long.valueOf(1L << 40);
                }
                if (name.equals("toString")) {
                    return "proxy!";
                }
                if (name.equals("hashCode")) {
                    return Integer.valueOf(77);
                }
                if (name.equals("equals")) {
                    return Boolean.valueOf(proxy == args[0]);
                }
                if (name.equals("nothing")) {
                    throw new IllegalStateException("no");
                }
                return null;
            }
        };
        out.append(" proxy:");
        Greeter greeter = (Greeter) java.lang.reflect.Proxy.newProxyInstance(
                Cases.class.getClassLoader(), new Class<?>[] {Greeter.class, Runnable.class}, handler);
        out.append(greeter.greet("you", 2)).append(greeter.count()).append(greeter.toString())
                .append(greeter.hashCode()).append(greeter.equals(greeter))
                .append(greeter.equals("x"));
        ((Runnable) greeter).run();
        try {
            greeter.nothing();
        } catch (IllegalStateException e) {
            out.append(e.getMessage());
        }
        Object second = java.lang.reflect.Proxy.newProxyInstance(
                Cases.class.getClassLoader(), new Class<?>[] {Greeter.class, Runnable.class}, handler);
        out.append(java.lang.reflect.Proxy.isProxyClass(greeter.getClass()))
                .append(java.lang.reflect.Proxy.isProxyClass(String.class))
                .append(java.lang.reflect.Proxy.getInvocationHandler(greeter) == handler)
                .append(second.getClass() == greeter.getClass())
                .append(greeter instanceof Runnable)
                .append(greeter.getClass().getInterfaces().length)
                .append(java.lang.reflect.Modifier.isFinal(greeter.getClass().getModifiers()));
        try {
            java.lang.reflect.Proxy.newProxyInstance(Cases.class.getClassLoader(),
                    new Class<?>[] {String.class}, handler);
        } catch (IllegalArgumentException e) {
            out.append(" 인터페이스아님");
        }
        return out.toString();
    }
}
