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
