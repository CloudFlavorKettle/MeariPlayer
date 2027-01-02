/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

import java.lang.reflect.Array;
import java.util.ArrayList;

/**
 * 글에 붙은 꾸밈들의 표: 꾸밈 하나마다 시작·끝 자리와 붙인 방식. SpannableString과
 * SpannableStringBuilder가 함께 쓴다. 붙인 순서를 지킨다.
 */
final class SpanTable {
    private final ArrayList<Object> spans = new ArrayList<Object>();
    private final ArrayList<int[]> places = new ArrayList<int[]>();

    /** `source`가 꾸밈 붙은 글이면 `start..end`에 걸친 꾸밈을 `offset`만큼 옮겨 베낀다. */
    void copyFrom(CharSequence source, int start, int end, int offset) {
        if (!(source instanceof Spanned)) {
            return;
        }
        Spanned spanned = (Spanned) source;
        Object[] all = spanned.getSpans(start, end, Object.class);
        for (int i = 0; i < all.length; i++) {
            int from = Math.max(spanned.getSpanStart(all[i]), start);
            int to = Math.min(spanned.getSpanEnd(all[i]), end);
            if (from <= to) {
                set(all[i], from - start + offset, to - start + offset,
                        spanned.getSpanFlags(all[i]));
            }
        }
    }

    void set(Object what, int start, int end, int flags) {
        if (what == null) {
            throw new NullPointerException("span == null");
        }
        int at = indexOf(what);
        int[] place = new int[] {start, end, flags};
        if (at >= 0) {
            places.set(at, place);
        } else {
            spans.add(what);
            places.add(place);
        }
    }

    static void check(int start, int end, int length) {
        if (end < start) {
            throw new IndexOutOfBoundsException("setSpan (" + start + " ... " + end
                    + ") has end before start");
        }
        if (start < 0 || end > length) {
            throw new IndexOutOfBoundsException("setSpan (" + start + " ... " + end
                    + ") ends beyond length " + length);
        }
    }

    void remove(Object what) {
        int at = indexOf(what);
        if (at >= 0) {
            spans.remove(at);
            places.remove(at);
        }
    }

    void clear() {
        spans.clear();
        places.clear();
    }

    private int indexOf(Object what) {
        for (int i = 0; i < spans.size(); i++) {
            if (spans.get(i) == what) {
                return i;
            }
        }
        return -1;
    }

    int start(Object what) {
        int at = indexOf(what);
        return at < 0 ? -1 : places.get(at)[0];
    }

    int end(Object what) {
        int at = indexOf(what);
        return at < 0 ? -1 : places.get(at)[1];
    }

    int flags(Object what) {
        int at = indexOf(what);
        return at < 0 ? 0 : places.get(at)[2];
    }

    private boolean touches(int[] place, int start, int end) {
        if (place[0] > end || place[1] < start) {
            return false;
        }
        // 길이가 있는 꾸밈이 물은 범위의 끝에만 닿아 있으면 걸친 것이 아니다.
        if (place[0] != place[1] && start != end) {
            if (place[0] == end || place[1] == start) {
                return false;
            }
        }
        return true;
    }

    @SuppressWarnings("unchecked")
    <T> T[] get(int start, int end, Class<T> type) {
        ArrayList<Object> found = new ArrayList<Object>();
        for (int i = 0; i < spans.size(); i++) {
            Object span = spans.get(i);
            if (touches(places.get(i), start, end) && (type == null || type.isInstance(span))) {
                found.add(span);
            }
        }
        Class<?> element = type == null ? Object.class : type;
        T[] result = (T[]) Array.newInstance(element, found.size());
        for (int i = 0; i < result.length; i++) {
            result[i] = (T) found.get(i);
        }
        return result;
    }

    int nextTransition(int start, int limit, Class type) {
        for (int i = 0; i < spans.size(); i++) {
            if (type != null && !type.isInstance(spans.get(i))) {
                continue;
            }
            int[] place = places.get(i);
            if (place[0] > start && place[0] < limit) {
                limit = place[0];
            }
            if (place[1] > start && place[1] < limit) {
                limit = place[1];
            }
        }
        return limit;
    }

    /** 글의 `start..end`가 길이 `added`의 글로 바뀌었을 때 꾸밈의 자리를 맞춘다. */
    void replaced(int start, int end, int added) {
        int shift = added - (end - start);
        for (int i = spans.size() - 1; i >= 0; i--) {
            int[] place = places.get(i);
            boolean hadLength = place[0] != place[1];
            place[0] = moved(place[0], start, end, added, shift, false);
            place[1] = moved(place[1], start, end, added, shift, true);
            if (place[1] < place[0]) {
                place[1] = place[0];
            }
            // 지워진 글에만 붙어 있던 꾸밈은 함께 사라진다.
            if (hadLength && place[0] == place[1] && end > start) {
                spans.remove(i);
                places.remove(i);
            }
        }
    }

    private static int moved(int at, int start, int end, int added, int shift, boolean isEnd) {
        if (at < start || (at == start && !isEnd)) {
            return at;
        }
        if (at == start) {
            // 끝이 넣는 자리에 닿아 있으면 넣은 글을 품지 않는다.
            return end > start ? at : at;
        }
        if (at >= end) {
            return at + shift;
        }
        // 바뀐 글의 안쪽에 있던 자리.
        return isEnd ? start + added : start;
    }
}
