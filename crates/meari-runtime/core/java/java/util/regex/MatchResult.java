/*
 * 메아리 플레이어가 직접 쓴 파일. 공개된 API 설명에 맞춰 썼다.
 */
package java.util.regex;

/** 정규식으로 찾은 것 하나: 전체와 묶음들의 자리와 글자. */
public interface MatchResult {
    int start();

    int start(int group);

    int end();

    int end(int group);

    String group();

    String group(int group);

    int groupCount();
}
