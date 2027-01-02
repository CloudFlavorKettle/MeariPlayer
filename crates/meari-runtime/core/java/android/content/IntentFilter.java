/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import java.util.ArrayList;
import java.util.Iterator;

/** 어떤 방송을 받을지 적은 것. 메아리는 동작(action)과 분류(category)만 본다. */
public class IntentFilter {
    public static final int SYSTEM_HIGH_PRIORITY = 1000;
    public static final int SYSTEM_LOW_PRIORITY = -1000;

    private final ArrayList<String> actions = new ArrayList<String>();
    private final ArrayList<String> categories = new ArrayList<String>();
    private final ArrayList<String> schemes = new ArrayList<String>();
    private int priority;

    public IntentFilter() {
    }

    public IntentFilter(String action) {
        actions.add(action);
    }

    public IntentFilter(String action, String dataType) {
        actions.add(action);
    }

    public IntentFilter(IntentFilter other) {
        actions.addAll(other.actions);
        categories.addAll(other.categories);
        schemes.addAll(other.schemes);
        priority = other.priority;
    }

    public static IntentFilter create(String action, String dataType) {
        return new IntentFilter(action, dataType);
    }

    public final void addAction(String action) {
        if (!actions.contains(action)) {
            actions.add(action);
        }
    }

    public final int countActions() {
        return actions.size();
    }

    public final String getAction(int index) {
        return actions.get(index);
    }

    public final boolean hasAction(String action) {
        return action != null && actions.contains(action);
    }

    public final boolean matchAction(String action) {
        return hasAction(action);
    }

    public static final int MATCH_CATEGORY_MASK = 0x0fff0000;
    public static final int MATCH_ADJUSTMENT_MASK = 0x0000ffff;
    public static final int MATCH_ADJUSTMENT_NORMAL = 0x8000;
    public static final int MATCH_CATEGORY_EMPTY = 0x0100000;
    public static final int MATCH_CATEGORY_SCHEME = 0x0200000;
    public static final int MATCH_CATEGORY_HOST = 0x0300000;
    public static final int MATCH_CATEGORY_PORT = 0x0400000;
    public static final int MATCH_CATEGORY_PATH = 0x0500000;
    public static final int MATCH_CATEGORY_TYPE = 0x0600000;
    public static final int NO_MATCH_TYPE = -1;
    public static final int NO_MATCH_DATA = -2;
    public static final int NO_MATCH_ACTION = -3;
    public static final int NO_MATCH_CATEGORY = -4;

    /**
     * 이 조건에 맞는가. 맞으면 양수(어떻게 맞았는지), 아니면 NO_MATCH_* 가운데 하나.
     * 메아리는 이름(action), 분류(category), 자료 주소의 종류(scheme)만 따진다: 자료의 형(type)과
     * 주소의 나머지(호스트·경로)는 보지 않는다.
     */
    public final int match(String action, String type, String scheme, android.net.Uri data,
            java.util.Set<String> categories, String logTag) {
        if (action != null && !matchAction(action)) {
            return NO_MATCH_ACTION;
        }
        if (matchCategories(categories) != null) {
            return NO_MATCH_CATEGORY;
        }
        if (schemes.isEmpty()) {
            boolean plain = scheme == null || "".equals(scheme) || "content".equals(scheme)
                    || "file".equals(scheme);
            if (!plain) {
                return NO_MATCH_DATA;
            }
            return MATCH_CATEGORY_EMPTY + MATCH_ADJUSTMENT_NORMAL;
        }
        if (scheme == null || !schemes.contains(scheme)) {
            return NO_MATCH_DATA;
        }
        return MATCH_CATEGORY_SCHEME + MATCH_ADJUSTMENT_NORMAL;
    }

    public final int match(android.content.ContentResolver resolver, Intent intent,
            boolean resolve, String logTag) {
        return match(intent.getAction(), intent.getType(), intent.getScheme(), intent.getData(),
                intent.getCategories(), logTag);
    }

    /** 찾는 분류가 모두 이 조건에 있으면 null, 아니면 없는 첫 분류. */
    public final String matchCategories(java.util.Set<String> wanted) {
        if (wanted == null) {
            return null;
        }
        for (String category : wanted) {
            if (!categories.contains(category)) {
                return category;
            }
        }
        return null;
    }

    public final Iterator<String> actionsIterator() {
        return actions.iterator();
    }

    public final void addCategory(String category) {
        if (!categories.contains(category)) {
            categories.add(category);
        }
    }

    public final int countCategories() {
        return categories.size();
    }

    public final String getCategory(int index) {
        return categories.get(index);
    }

    public final boolean hasCategory(String category) {
        return categories.contains(category);
    }

    public final void addDataScheme(String scheme) {
        schemes.add(scheme);
    }

    public final int countDataSchemes() {
        return schemes.size();
    }

    public final String getDataScheme(int index) {
        return schemes.get(index);
    }

    public final boolean hasDataScheme(String scheme) {
        return schemes.contains(scheme);
    }

    public final void addDataType(String type) {
    }

    public final void setPriority(int priority) {
        this.priority = priority;
    }

    public final int getPriority() {
        return priority;
    }
}
