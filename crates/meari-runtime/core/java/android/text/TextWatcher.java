/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/** 입력창의 글자가 바뀔 때 알림을 받는 것. */
public interface TextWatcher {
    /** s의 start부터 count개가 after개의 새 글자로 바뀌려 한다. */
    void beforeTextChanged(CharSequence s, int start, int count, int after);

    /** s의 start부터 count개가 방금 들어왔다. 그 자리에 있던 글자는 before개였다. */
    void onTextChanged(CharSequence s, int start, int before, int count);

    /** 글자가 바뀌었다. */
    void afterTextChanged(Editable s);
}
