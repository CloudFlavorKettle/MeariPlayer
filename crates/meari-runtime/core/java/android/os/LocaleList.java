/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import java.util.Locale;

/** 사용자가 고른 언어들의 차례. 메아리에서는 언제나 하나(Locale.getDefault())다. */
public final class LocaleList {
    private final Locale[] list;

    public LocaleList(Locale... list) {
        this.list = list.clone();
    }

    public static LocaleList getDefault() {
        return new LocaleList(Locale.getDefault());
    }

    public static LocaleList getAdjustedDefault() {
        return getDefault();
    }

    public static LocaleList getEmptyLocaleList() {
        return new LocaleList();
    }

    public Locale get(int index) {
        return index >= 0 && index < list.length ? list[index] : null;
    }

    public boolean isEmpty() {
        return list.length == 0;
    }

    public int size() {
        return list.length;
    }

    public int indexOf(Locale locale) {
        for (int i = 0; i < list.length; i++) {
            if (list[i].equals(locale)) {
                return i;
            }
        }
        return -1;
    }

    public String toLanguageTags() {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < list.length; i++) {
            if (i > 0) {
                out.append(',');
            }
            out.append(list[i].getLanguage());
            if (list[i].getCountry().length() > 0) {
                out.append('-').append(list[i].getCountry());
            }
        }
        return out.toString();
    }

    @Override
    public String toString() {
        return "[" + toLanguageTags() + "]";
    }
}
