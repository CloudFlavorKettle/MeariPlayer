/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import dev.meari.android.Host;

/** 메뉴 XML(R.menu.*)을 읽어 항목들을 메뉴에 넣는다. */
public class MenuInflater {
    private final Context context;

    public MenuInflater(Context context) {
        this.context = context;
    }

    public void inflate(int menuRes, Menu menu) {
        Host.inflateMenu(context, menuRes, menu);
    }
}
