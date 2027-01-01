/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import dev.meari.android.Host;

/** 화면 XML(R.layout.*)을 읽어 뷰들을 만든다. */
public class LayoutInflater {
    private final Context context;

    protected LayoutInflater(Context context) {
        this.context = context;
    }

    public static LayoutInflater from(Context context) {
        return new LayoutInflater(context);
    }

    public Context getContext() {
        return context;
    }

    public View inflate(int resource, ViewGroup root) {
        return inflate(resource, root, root != null);
    }

    /** attachToRoot가 참이면 만든 뷰를 root에 넣고 root를 돌려준다. */
    public View inflate(int resource, ViewGroup root, boolean attachToRoot) {
        View view = Host.inflate(context, resource);
        if (root != null && attachToRoot) {
            root.addView(view);
            return root;
        }
        return view;
    }

    public LayoutInflater cloneInContext(Context newContext) {
        return new LayoutInflater(newContext);
    }
}
