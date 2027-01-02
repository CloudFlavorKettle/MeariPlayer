/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/**
 * 고칠 수 있는 글. 입력창(EditText)의 getText()가 돌려준다. 고치면 입력창의 글자가
 * 바로 바뀐다. 입력창의 글에는 꾸밈(span)이 붙지 않고(받기만 한다) 글자 거르개
 * (InputFilter)는 부르지 않는다. 폰의 것과 달리 Appendable은 아니다 (append는 있다).
 */
public interface Editable extends CharSequence, Spannable {
    Editable replace(int st, int en, CharSequence source, int start, int end);

    Editable replace(int st, int en, CharSequence text);

    Editable insert(int where, CharSequence text, int start, int end);

    Editable insert(int where, CharSequence text);

    Editable delete(int st, int en);

    Editable append(CharSequence text);

    Editable append(CharSequence text, int start, int end);

    Editable append(char text);

    void clear();

    void clearSpans();

    void setFilters(InputFilter[] filters);

    InputFilter[] getFilters();

    /** 글에서 고칠 수 있는 글을 만들어 주는 것. */
    public static class Factory {
        private static final Factory instance = new Factory();

        public static Factory getInstance() {
            return instance;
        }

        public Editable newEditable(CharSequence source) {
            return new SpannableStringBuilder(source);
        }
    }
}
