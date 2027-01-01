/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 기기와 안드로이드 버전의 정보. 메아리는 안드로이드 6.0(API 23)의 모습으로 대답한다. */
public class Build {
    public static final String BOARD = "meari";
    public static final String BRAND = "Meari";
    public static final String DEVICE = "meari";
    public static final String DISPLAY = "Meari";
    public static final String FINGERPRINT = "Meari/meari/meari:6.0/0/0:user/release-keys";
    public static final String HARDWARE = "meari";
    public static final String ID = "MEARI";
    public static final String MANUFACTURER = "Meari";
    public static final String MODEL = "Meari Player";
    public static final String PRODUCT = "meari";
    public static final String TAGS = "release-keys";
    public static final String TYPE = "user";
    public static final String CPU_ABI = "";
    public static final String CPU_ABI2 = "";
    public static final String[] SUPPORTED_ABIS = new String[0];
    public static final String SERIAL = "unknown";
    public static final long TIME = 0;

    public static class VERSION {
        public static final int SDK_INT = 23;
        public static final String SDK = "23";
        public static final String RELEASE = "6.0";
        public static final String CODENAME = "REL";
        public static final String INCREMENTAL = "0";
    }

    public static class VERSION_CODES {
        public static final int BASE = 1;
        public static final int CUPCAKE = 3;
        public static final int DONUT = 4;
        public static final int ECLAIR = 5;
        public static final int FROYO = 8;
        public static final int GINGERBREAD = 9;
        public static final int HONEYCOMB = 11;
        public static final int ICE_CREAM_SANDWICH = 14;
        public static final int JELLY_BEAN = 16;
        public static final int KITKAT = 19;
        public static final int LOLLIPOP = 21;
        public static final int M = 23;
    }
}
