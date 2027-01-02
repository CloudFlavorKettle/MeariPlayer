/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.text.Editable;
import android.widget.TextView;

/**
 * 입력창의 글자를 보고 고치는 창구. 글자는 런타임의 입력창에 있고, 여기서 고치면 그
 * 입력창이 바로 바뀐다 (지켜보는 TextWatcher에게도 알려진다).
 */
public final class EditableText implements Editable {
    private final TextView view;

    public EditableText(TextView view) {
        this.view = view;
    }

    @Override
    public String toString() {
        return Host.editText(view);
    }

    @Override
    public int length() {
        return toString().length();
    }

    @Override
    public char charAt(int index) {
        return toString().charAt(index);
    }

    @Override
    public CharSequence subSequence(int start, int end) {
        return toString().substring(start, end);
    }

    @Override
    public Editable replace(int st, int en, CharSequence text) {
        Host.editReplace(view, st, en, String.valueOf(text));
        return this;
    }

    @Override
    public Editable replace(int st, int en, CharSequence source, int start, int end) {
        return replace(st, en, source.subSequence(start, end));
    }

    @Override
    public Editable insert(int where, CharSequence text) {
        return replace(where, where, text);
    }

    @Override
    public Editable insert(int where, CharSequence text, int start, int end) {
        return replace(where, where, text.subSequence(start, end));
    }

    @Override
    public Editable delete(int st, int en) {
        return replace(st, en, "");
    }

    @Override
    public Editable append(CharSequence text) {
        int end = length();
        return replace(end, end, text);
    }

    @Override
    public Editable append(CharSequence text, int start, int end) {
        return append(text.subSequence(start, end));
    }

    @Override
    public Editable append(char text) {
        return append(String.valueOf(text));
    }

    @Override
    public void clear() {
        replace(0, length(), "");
    }

    // 입력창의 글에는 꾸밈이 붙지 않는다: 받기만 하고, 물으면 없다고 답한다.
    @Override
    public void clearSpans() {
    }

    @Override
    public void setSpan(Object what, int start, int end, int flags) {
    }

    @Override
    public void removeSpan(Object what) {
    }

    @Override
    @SuppressWarnings("unchecked")
    public <T> T[] getSpans(int start, int end, Class<T> type) {
        Class<?> element = type == null ? Object.class : type;
        return (T[]) java.lang.reflect.Array.newInstance(element, 0);
    }

    @Override
    public int getSpanStart(Object tag) {
        return -1;
    }

    @Override
    public int getSpanEnd(Object tag) {
        return -1;
    }

    @Override
    public int getSpanFlags(Object tag) {
        return 0;
    }

    @Override
    public int nextSpanTransition(int start, int limit, Class type) {
        return limit;
    }

    @Override
    public void setFilters(android.text.InputFilter[] filters) {
        this.filters = filters;
    }

    @Override
    public android.text.InputFilter[] getFilters() {
        return filters;
    }

    private android.text.InputFilter[] filters = new android.text.InputFilter[0];
}
