package dev.meari.corelib;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collections;
import java.util.Comparator;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.LinkedList;
import java.util.List;
import java.util.Map;
import java.util.NoSuchElementException;
import java.util.TreeMap;
import java.util.TreeSet;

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
}
