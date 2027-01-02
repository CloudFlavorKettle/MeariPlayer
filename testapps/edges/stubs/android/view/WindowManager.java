// 컴파일할 때만 쓰는 껍데기: 이 앱을 빌드하는 android.jar(API 23)에 없는 새 API의 모양만 적었다.
// APK에는 들어가지 않는다 (실행할 때는 메아리의 것이 쓰인다).
package android.view;

public interface WindowManager {
    class LayoutParams extends ViewGroup.LayoutParams {
        public static final int LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES = 1;
        public int layoutInDisplayCutoutMode;

        public LayoutParams() {
            super(-1, -1);
        }
    }
}
