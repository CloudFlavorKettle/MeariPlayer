/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.runtime;

import java.util.Collection;
import java.util.Collections;
import java.util.Comparator;
import java.util.Iterator;
import java.util.List;
import java.util.ListIterator;
import java.util.Map;
import java.util.function.BiConsumer;
import java.util.function.BiFunction;
import java.util.function.Consumer;
import java.util.function.Function;
import java.util.function.Predicate;
import java.util.function.ToIntFunction;
import java.util.function.UnaryOperator;

/**
 * 요즘 자바가 옛 클래스·인터페이스에 덧붙인 메서드들. 가져온 부품(안드로이드 6.0)에는 없어서,
 * 런타임이 그 클래스에 같은 이름의 메서드를 덧붙이고 일은 여기에 맡긴다
 * (`intrinsics.rs`의 표). 인스턴스 메서드는 받는 객체가 첫 인자다.
 */
public final class Newer {
    private Newer() {
    }

    // ----- Map -----

    public static Object getOrDefault(Map map, Object key, Object fallback) {
        Object value = map.get(key);
        return value != null || map.containsKey(key) ? value : fallback;
    }

    public static void forEach(Map map, BiConsumer action) {
        if (action == null) {
            throw new NullPointerException();
        }
        Iterator entries = map.entrySet().iterator();
        while (entries.hasNext()) {
            Map.Entry entry = (Map.Entry) entries.next();
            action.accept(entry.getKey(), entry.getValue());
        }
    }

    public static void replaceAll(Map map, BiFunction function) {
        if (function == null) {
            throw new NullPointerException();
        }
        Iterator entries = map.entrySet().iterator();
        while (entries.hasNext()) {
            Map.Entry entry = (Map.Entry) entries.next();
            entry.setValue(function.apply(entry.getKey(), entry.getValue()));
        }
    }

    public static Object putIfAbsent(Map map, Object key, Object value) {
        Object old = map.get(key);
        if (old == null) {
            old = map.put(key, value);
        }
        return old;
    }

    public static boolean remove(Map map, Object key, Object value) {
        Object old = map.get(key);
        if (!same(old, value) || (old == null && !map.containsKey(key))) {
            return false;
        }
        map.remove(key);
        return true;
    }

    public static boolean replace(Map map, Object key, Object oldValue, Object newValue) {
        Object old = map.get(key);
        if (!same(old, oldValue) || (old == null && !map.containsKey(key))) {
            return false;
        }
        map.put(key, newValue);
        return true;
    }

    public static Object replace(Map map, Object key, Object value) {
        Object old = map.get(key);
        if (old != null || map.containsKey(key)) {
            old = map.put(key, value);
        }
        return old;
    }

    public static Object computeIfAbsent(Map map, Object key, Function function) {
        if (function == null) {
            throw new NullPointerException();
        }
        Object value = map.get(key);
        if (value == null) {
            value = function.apply(key);
            if (value != null) {
                map.put(key, value);
            }
        }
        return value;
    }

    public static Object computeIfPresent(Map map, Object key, BiFunction function) {
        if (function == null) {
            throw new NullPointerException();
        }
        Object old = map.get(key);
        if (old == null) {
            return null;
        }
        Object value = function.apply(key, old);
        if (value != null) {
            map.put(key, value);
        } else {
            map.remove(key);
        }
        return value;
    }

    public static Object compute(Map map, Object key, BiFunction function) {
        if (function == null) {
            throw new NullPointerException();
        }
        Object old = map.get(key);
        Object value = function.apply(key, old);
        if (value != null) {
            map.put(key, value);
        } else if (old != null || map.containsKey(key)) {
            map.remove(key);
        }
        return value;
    }

    public static Object merge(Map map, Object key, Object value, BiFunction function) {
        if (function == null || value == null) {
            throw new NullPointerException();
        }
        Object old = map.get(key);
        Object merged = old == null ? value : function.apply(old, value);
        if (merged != null) {
            map.put(key, merged);
        } else {
            map.remove(key);
        }
        return merged;
    }

    private static boolean same(Object a, Object b) {
        return a == null ? b == null : a.equals(b);
    }

    // ----- Iterable, Collection, List, Iterator -----

    public static void forEach(Iterable items, Consumer action) {
        if (action == null) {
            throw new NullPointerException();
        }
        Iterator each = items.iterator();
        while (each.hasNext()) {
            action.accept(each.next());
        }
    }

    public static boolean removeIf(Collection items, Predicate filter) {
        if (filter == null) {
            throw new NullPointerException();
        }
        boolean removed = false;
        Iterator each = items.iterator();
        while (each.hasNext()) {
            if (filter.test(each.next())) {
                each.remove();
                removed = true;
            }
        }
        return removed;
    }

    public static void replaceAll(List list, UnaryOperator operator) {
        if (operator == null) {
            throw new NullPointerException();
        }
        ListIterator each = list.listIterator();
        while (each.hasNext()) {
            each.set(operator.apply(each.next()));
        }
    }

    public static void sort(List list, Comparator order) {
        Collections.sort(list, order);
    }

    public static void forEachRemaining(Iterator each, Consumer action) {
        if (action == null) {
            throw new NullPointerException();
        }
        while (each.hasNext()) {
            action.accept(each.next());
        }
    }

    // ----- Comparator -----

    public static Comparator reversed(Comparator order) {
        return Collections.reverseOrder(order);
    }

    public static Comparator thenComparing(final Comparator first, final Comparator second) {
        if (second == null) {
            throw new NullPointerException();
        }
        return new Comparator() {
            @Override
            public int compare(Object a, Object b) {
                int result = first.compare(a, b);
                return result != 0 ? result : second.compare(a, b);
            }
        };
    }

    public static Comparator thenComparing(Comparator first, Function key) {
        return thenComparing(first, comparing(key));
    }

    public static Comparator naturalOrder() {
        return new Comparator() {
            @Override
            public int compare(Object a, Object b) {
                return ((Comparable) a).compareTo(b);
            }
        };
    }

    public static Comparator reverseOrder() {
        return Collections.reverseOrder();
    }

    public static Comparator comparing(final Function key) {
        if (key == null) {
            throw new NullPointerException();
        }
        return new Comparator() {
            @Override
            public int compare(Object a, Object b) {
                return ((Comparable) key.apply(a)).compareTo(key.apply(b));
            }
        };
    }

    public static Comparator comparing(final Function key, final Comparator order) {
        if (key == null || order == null) {
            throw new NullPointerException();
        }
        return new Comparator() {
            @Override
            public int compare(Object a, Object b) {
                return order.compare(key.apply(a), key.apply(b));
            }
        };
    }

    public static Comparator comparingInt(final ToIntFunction key) {
        if (key == null) {
            throw new NullPointerException();
        }
        return new Comparator() {
            @Override
            public int compare(Object a, Object b) {
                int x = key.applyAsInt(a);
                int y = key.applyAsInt(b);
                return x < y ? -1 : (x == y ? 0 : 1);
            }
        };
    }

    // ----- Objects -----

    public static boolean isNull(Object object) {
        return object == null;
    }

    public static boolean nonNull(Object object) {
        return object != null;
    }

    public static Object requireNonNullElse(Object object, Object fallback) {
        if (object != null) {
            return object;
        }
        if (fallback == null) {
            throw new NullPointerException("defaultObj");
        }
        return fallback;
    }

    // ----- 부호 없는 수로 다루기 (Integer, Long) -----

    public static int compareUnsigned(int a, int b) {
        int x = a ^ Integer.MIN_VALUE;
        int y = b ^ Integer.MIN_VALUE;
        return x < y ? -1 : (x == y ? 0 : 1);
    }

    public static int divideUnsigned(int a, int b) {
        return (int) (toUnsignedLong(a) / toUnsignedLong(b));
    }

    public static int remainderUnsigned(int a, int b) {
        return (int) (toUnsignedLong(a) % toUnsignedLong(b));
    }

    public static long toUnsignedLong(int value) {
        return value & 0xFFFFFFFFL;
    }

    public static String toUnsignedString(int value) {
        return Long.toString(toUnsignedLong(value));
    }

    public static String toUnsignedString(int value, int radix) {
        return Long.toString(toUnsignedLong(value), radix);
    }

    public static int parseUnsignedInt(String text) {
        return parseUnsignedInt(text, 10);
    }

    public static int parseUnsignedInt(String text, int radix) {
        if (text == null) {
            throw new NumberFormatException("null");
        }
        if (text.length() > 0 && text.charAt(0) == '-') {
            throw new NumberFormatException("Illegal leading minus sign on unsigned string " + text);
        }
        long value = Long.parseLong(text, radix);
        if ((value & 0xFFFFFFFF00000000L) != 0) {
            throw new NumberFormatException("String value " + text + " exceeds range of unsigned int");
        }
        return (int) value;
    }

    public static int compareUnsigned(long a, long b) {
        long x = a ^ Long.MIN_VALUE;
        long y = b ^ Long.MIN_VALUE;
        return x < y ? -1 : (x == y ? 0 : 1);
    }

    public static long divideUnsigned(long a, long b) {
        if (b < 0) {
            // 나누는 수가 2^63 이상이면 몫은 0 아니면 1이다.
            return compareUnsigned(a, b) < 0 ? 0 : 1;
        }
        if (a >= 0) {
            return a / b;
        }
        long quotient = ((a >>> 1) / b) << 1;
        long rest = a - quotient * b;
        return quotient + (compareUnsigned(rest, b) >= 0 ? 1 : 0);
    }

    public static long remainderUnsigned(long a, long b) {
        return a - divideUnsigned(a, b) * b;
    }

    public static String toUnsignedString(long value) {
        if (value >= 0) {
            return Long.toString(value);
        }
        long quotient = divideUnsigned(value, 10);
        return Long.toString(quotient) + (value - quotient * 10);
    }
}
