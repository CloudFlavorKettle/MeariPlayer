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

    /** 앱의 저장 폴더 경로 (/data/data/패키지). */
    public static native String dataDir();
}
