/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

/** 안드로이드의 찾기 기능. 메아리에는 없어서 찾기 설정을 물으면 null이다. */
public class SearchManager {
    public static final String QUERY = "query";
    public static final String USER_QUERY = "user_query";
    public static final String APP_DATA = "app_data";
    public static final String SUGGEST_COLUMN_TEXT_1 = "suggest_text_1";
    public static final String SUGGEST_COLUMN_TEXT_2 = "suggest_text_2";
    public static final String SUGGEST_COLUMN_INTENT_DATA = "suggest_intent_data";
    public static final String SUGGEST_URI_PATH_QUERY = "search_suggest_query";

    public SearchableInfo getSearchableInfo(android.content.ComponentName componentName) {
        return null;
    }

    public void startSearch(String initialQuery, boolean selectInitialQuery,
            android.content.ComponentName launchActivity, android.os.Bundle appSearchData,
            boolean globalSearch) {
    }

    public void stopSearch() {
    }
}
