/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

/** 자바로 쓴 안드로이드 부품이 런타임(Rust)에 묻는 것들. */
public final class Host {
    private Host() {
    }

    /** 앱 창 안쪽의 너비(픽셀). 아직 한 번도 그리지 않았으면 기본 창 크기. */
    public static native int windowWidth();

    public static native int windowHeight();

    /** 이 뷰를 앱이 직접 그리는 곳(SurfaceView)으로 만든다. */
    public static native void makeSurface(android.view.View view);

    /** 그릴 곳의 Canvas를 내준다. 아직 그릴 곳이 없거나 이미 내준 뒤면 null. */
    public static native android.graphics.Canvas lockCanvas(android.view.View view);

    /** 다 그린 것을 화면에 보이게 한다. */
    public static native void unlockCanvasAndPost(android.view.View view);

    /** Resources.getDisplayMetrics: 지금 화면(앱 창)의 크기와 밀도. */
    public static android.util.DisplayMetrics displayMetrics() {
        android.util.DisplayMetrics metrics = new android.util.DisplayMetrics();
        new android.view.Display(Host.class).getMetrics(metrics);
        return metrics;
    }

    /** 받아 주기만 하고 하는 일이 없는 기능의 이름을 적어 둔다. */
    public static native void notice(String what);

    /** 앱이 시작한 뒤 흐른 시간(밀리초). */
    public static native long uptimeMillis();

    /** 지금 도는 스레드가 main인가. */
    public static native boolean onMainThread();

    /** 쪽지를 main의 줄에 세운다. when(uptimeMillis 기준)이 되면 target이 처리한다. */
    public static native void enqueue(android.os.Message message, long when);

    /**
     * 줄에서 쪽지를 뺀다. how 0: what이 같은 것, 1: 할 일(callback)이 같은 것,
     * 2: 전부. token이 null이 아니면 obj가 token인 것만.
     */
    public static native void removeMessages(
            android.os.Handler handler, int what, Object token, Runnable callback, int how);

    public static native boolean hasMessages(android.os.Handler handler, int what);

    private static android.os.Handler main;

    private static android.os.Handler mainHandler() {
        if (main == null) {
            main = new android.os.Handler(android.os.Looper.getMainLooper());
        }
        return main;
    }

    /** View.post 등: 할 일을 main 스레드에 맡긴다. */
    public static boolean postToMain(Runnable action, long delayMillis) {
        return mainHandler().postDelayed(action, delayMillis);
    }

    public static boolean removeFromMain(Runnable action) {
        mainHandler().removeCallbacks(action);
        return true;
    }

    /** Activity.runOnUiThread: main에서 불렀으면 바로 하고, 아니면 맡긴다. */
    public static void runOnMain(Runnable action) {
        if (onMainThread()) {
            action.run();
        } else {
            mainHandler().post(action);
        }
    }

    /** 앱의 저장 폴더 경로 (/data/data/패키지). */
    public static native String dataDir();

    /** 대화 상자를 화면 위에 띄운다. root가 그 내용이다. */
    public static native void showDialog(android.app.Dialog dialog, android.view.View root);

    /** 띄운 대화 상자를 내린다. */
    public static native void hideDialog(android.app.Dialog dialog);

    /** 잠깐 뜨는 알림의 글자를 정한다. null이면 지운다. */
    public static native void toast(String text);

    /** 앱의 테마가 어두운 바탕인가. */
    /** 입력창의 글자. */
    public static native String editText(android.view.View view);

    /** 입력창 글자의 start..end를 text로 바꾼다. */
    public static native void editReplace(android.view.View view, int start, int end, String text);

    public static native boolean darkTheme();

    /** 화면 XML(R.layout.*)로 뷰들을 만든다. */
    public static native android.view.View inflate(android.content.Context context, int layout);

    /** 설정 화면 XML(R.xml.*)의 항목들을 만들어 root에 넣는다. */
    public static native void inflatePreferences(
            android.content.Context context, int xml, android.preference.PreferenceGroup root);

    /**
     * 뷰가 부모에게 바라는 크기(-1: 부모만큼, -2: 내용만큼, 그 밖: 픽셀)와
     * 남는 자리의 몫(weight), 부모 안에서의 정렬(gravity).
     */
    public static native void layout(
            android.view.View view, int width, int height, float weight, int gravity);

    /** XML 속성 하나를 글자로. 리소스를 가리키면 따라간다. 없으면 null. */
    public static native String attr(android.util.AttributeSet attributes, String name);

    /** 글자 배열 리소스를 가리키는 XML 속성의 글자들. 없으면 null. */
    public static native String[] attrArray(android.util.AttributeSet attributes, String name);

    /** 대화 상자와 설정 화면의 판 색. */
    public static int panelColor() {
        return darkTheme() ? 0xFF424242 : 0xFFFFFFFF;
    }

    /** 덜 중요한 글자(설명)의 색. */
    public static int dimTextColor() {
        return darkTheme() ? 0xFFBDBDBD : 0xFF757575;
    }

    /** 강조하는 색 (묶음 제목, 켜진 항목). */
    public static int accentColor() {
        return darkTheme() ? 0xFF80CBC4 : 0xFF00796B;
    }

    /** 구분선의 색. */
    public static int dividerColor() {
        return darkTheme() ? 0xFF616161 : 0xFFE0E0E0;
    }
}
