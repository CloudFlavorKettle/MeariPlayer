/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/** 글을 베낄 때 따라가지 않는 꾸밈이라는 표시. */
public interface NoCopySpan {
    /** 이 표시만 가진 빈 꾸밈. */
    public class Concrete implements NoCopySpan {
    }
}
