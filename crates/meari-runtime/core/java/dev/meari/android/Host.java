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
    /** 맨 위 화면의 내용 뷰. 없으면 빈 뷰. */
    public static native android.view.View decorView(android.view.Window window);

    // ---- 데이터베이스 (값의 모양: null, String, byte[], 길이 1인 long[]·double[]) ----

    /** 데이터베이스를 연다. path가 null이면 메모리 안에만 있는 것. 돌려주는 것은 번호. */
    public static native int dbOpen(String path, boolean create, boolean readOnly);

    public static native void dbClose(int handle);

    /** 명령을 돌리고 바뀐 줄 수를 돌려준다. */
    public static native int dbExec(int handle, String sql, Object[] args);

    public static native long dbLastInsert(int handle);

    /** 찾는다. 첫 칸은 칸 이름들(String[]), 그 뒤는 줄마다 Object[]. */
    public static native Object[] dbQuery(int handle, String sql, Object[] args);

    /** 이름(점으로 나눈 것)으로 클래스를 찾아 인자 없는 생성자로 만든다. */
    public static native Object newInstance(String className);

    /**
     * HTML(plain이면 꾸밈없는 글)을 덩어리들로 푼다. 돌려주는 것: 제목, 바탕색, 글자색, 그리고
     * 덩어리마다 글 일곱 개 (종류, 글, 링크들, 덧붙임, 들여쓰기, 가운데 여부, 색).
     */
    public static native String[] parseHtml(String html, boolean plain);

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

    /**
     * 화면(Activity)을 다른 화면 안에 품는다 (탭): 그 화면을 만들어 onCreate~onResume을 부르고
     * 그 내용 뷰를 돌려준다. 화면 더미에는 쌓지 않는다. 열 수 없으면 null.
     */
    public static native android.view.View embed(android.content.Intent intent);

    /** 매니페스트의 자료 창구들: [클래스 이름, 맡은 이름들(;로 나뉨), 클래스 이름, …]. */
    public static native String[] providers();

    /** 뷰에 옛 방식 움직임의 지금 모양을 건다: shape[0]은 비침, [1..7]은 변환. */
    public static native void setMotion(android.view.View view, float[] shape);

    /** 뷰에 걸린 움직임의 모양을 거둔다. */
    public static native void clearMotion(android.view.View view);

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

    /** 메인 스레드에 일을 맡기는 것 (View.getHandler도 이것을 준다). */
    public static android.os.Handler mainHandler() {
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

    /** 매니페스트에 적힌 그 Context의 테마 (화면이면 그 화면의 것, 아니면 앱의 것. 없으면 0). */
    public static native int manifestTheme(android.content.Context context);

    /** 테마(스타일들. 나중 것이 먼저다)에서 속성 하나를 찾아 적는다. 없으면 false. */
    public static native boolean themeValue(
            int[] styles, int attribute, android.util.TypedValue out, boolean resolveRefs);

    /** 테마와 화면 XML의 속성·기본 스타일에서 wanted의 값들을 찾는다. */
    public static native android.content.res.TypedArray styled(
            android.content.Context context, int[] styles, android.util.AttributeSet set,
            int[] wanted, int defStyleAttr, int defStyleRes);

    /** 위와 같지만 공장을 끼운 LayoutInflater를 거친다 (null이면 그 Context의 것을 찾아본다). */
    public static native android.view.View inflateWith(
            android.content.Context context, int layout, android.view.LayoutInflater inflater);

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

    /** XML 속성이 가리키는 리소스의 번호. 리소스를 가리키지 않으면 0. */
    public static native int attrResource(android.util.AttributeSet attributes, String name);

    /** 속성 묶음에 적힌 자리 값: 너비, 높이, 여백 넷(왼·위·오른·아래), 정렬, 몫(실수의 비트). */
    public static native int[] layoutAttrs(android.util.AttributeSet attributes);

    /** 맨 위 화면, 없으면 앱 객체. 둘 다 없으면 null. */
    public static native android.content.Context anyContext();

    /** 앱의 이름 (매니페스트의 label. 없으면 꾸러미 이름). */
    public static native String appLabel();

    /** 그 창을 가진 화면의 "화면을 담는 틀". 없으면 만든다. */
    public static native android.view.View contentFrame(android.view.Window window);

    /** 창의 내용을 이 뷰로 바꾼다 (그 창을 가진 화면의 것). */
    public static native void setWindowContent(android.view.Window window,
            android.view.View view);

    /** 앱 안의 XML 파일을 펴 준다: 조각마다 (이름, 이름 공간, 속성 묶음 또는 null). */
    public static native Object[] xmlNodes(int resource);

    /** 속성 묶음의 index째 속성의 이름 공간 (없으면 빈 글). */
    public static native String attrNamespace(android.util.AttributeSet attributes, int index);

    /** 뷰에 부모에게 바라는 크기가 정해져 있는가 (XML이나 코드로). */
    public static native boolean hasLayout(android.view.View view);

    /** 파일로 된 리소스(그림, XML)의 APK 안 경로. 파일이 아니면 null. */
    public static native String resourcePath(int id);

    /** APK 안의 파일 내용. 없으면 null. */
    public static native byte[] apkFile(String path);

    /** APK 안 폴더에 든 이름들. */
    public static native String[] apkList(String folder);

    /** 그 파일이 맞춰진 화면 밀도 (dpi). 상관없으면 0. */
    public static native int resourceDensity(int id);

    /**
     * 그림 파일(PNG)의 내용을 Bitmap으로. density가 기준(160)보다 높으면 그만큼 줄인다.
     * 읽을 수 없으면 null.
     */
    public static native android.graphics.Bitmap decodeScaled(byte[] data, int density);

    public static android.graphics.Bitmap decodeImage(byte[] data) {
        return decodeScaled(data, 0);
    }

    public static native String packageName();

    /** 매니페스트에 적힌 앱의 판 이름과 번호. */
    public static native String versionName();

    public static native int versionCode();

    /** 앱을 켤 때 여는 화면의 클래스 이름. */
    public static native String launcherActivity();

    /** 알림을 띄우거나(같은 이름이면 바꾼다) 거둔다. 창이 윈도우의 알림으로 보여 준다. */
    public static native void notifyPost(String key, String title, String text, boolean ongoing);

    public static native void notifyCancel(String key);

    /** 공유 저장소의 뿌리 폴더. 이 컴퓨터에 이어져 있지 않으면 null. */
    public static native java.io.File sharedStorage();

    /** 매니페스트에 적힌 화면의 값들 (이름, 종류 "s"·"i"·"b", 값이 차례로). 그런 화면이 없으면 null. */
    public static native String[] activityMetaData(String className);

    /** 색 리소스의 값. 색이 아니면 null. */
    public static native Integer resourceColor(int id);

    /** 리소스 번호가 가리키는 그림 파일을 읽는다 (같은 그림은 한 번만). 없으면 null. */
    public static android.graphics.Bitmap bitmap(int id) {
        android.graphics.Bitmap bitmap = BITMAPS.get(id);
        if (bitmap == null) {
            String path = resourcePath(id);
            byte[] bytes = path == null ? null : apkFile(path);
            bitmap = bytes == null ? null : decodeScaled(bytes, resourceDensity(id));
            if (bitmap != null) {
                BITMAPS.put(id, bitmap);
            }
        }
        return bitmap;
    }

    /** res/raw 등 파일로 된 리소스의 내용. */
    public static java.io.InputStream openRaw(int id) {
        String path = resourcePath(id);
        byte[] bytes = path == null ? null : apkFile(path);
        if (bytes == null) {
            throw new android.content.res.Resources.NotFoundException(
                    "Resource ID #0x" + Integer.toHexString(id));
        }
        return new java.io.ByteArrayInputStream(bytes);
    }

    public static String format(String format, Object[] args) {
        return String.format(format, args);
    }

    public static Object service(android.content.Context context, String name) {
        if ("layout_inflater".equals(name)) {
            return android.view.LayoutInflater.from(context);
        }
        if ("phone".equals(name)) {
            return new android.telephony.TelephonyManager();
        }
        if ("search".equals(name)) {
            return new android.app.SearchManager();
        }
        if ("accessibility".equals(name)) {
            return new android.view.accessibility.AccessibilityManager();
        }
        if ("clipboard".equals(name)) {
            return new android.content.ClipboardManager();
        }
        if ("audio".equals(name)) {
            return new android.media.AudioManager();
        }
        if ("vibrator".equals(name)) {
            return new android.os.Vibrator();
        }
        if ("notification".equals(name)) {
            return new android.app.NotificationManager();
        }
        if ("alarm".equals(name)) {
            return new android.app.AlarmManager();
        }
        if ("power".equals(name)) {
            return new android.os.PowerManager();
        }
        if ("activity".equals(name)) {
            return new android.app.ActivityManager(context);
        }
        if ("uimode".equals(name)) {
            return new android.app.UiModeManager();
        }
        if ("appops".equals(name)) {
            return new android.app.AppOpsManager();
        }
        if ("user".equals(name)) {
            return new android.os.UserManager();
        }
        if ("usb".equals(name)) {
            return new android.hardware.usb.UsbManager();
        }
        if ("companiondevice".equals(name)) {
            return new android.companion.CompanionDeviceManager();
        }
        if ("bluetooth".equals(name)) {
            return new android.bluetooth.BluetoothManager();
        }
        if ("wifi".equals(name)) {
            return new android.net.wifi.WifiManager();
        }
        if ("textclassification".equals(name)) {
            return new android.view.textclassifier.TextClassificationManager();
        }
        if ("fingerprint".equals(name)) {
            return new android.hardware.fingerprint.FingerprintManager();
        }
        if ("device_policy".equals(name)) {
            return new android.app.admin.DevicePolicyManager();
        }
        if ("jobscheduler".equals(name)) {
            return new android.app.job.JobScheduler();
        }
        if ("connectivity".equals(name)) {
            return new android.net.ConnectivityManager();
        }
        if ("location".equals(name)) {
            return new android.location.LocationManager();
        }
        if ("keyguard".equals(name)) {
            return new android.app.KeyguardManager();
        }
        return null;
    }

    public static android.content.res.ColorStateList colors(int color) {
        return android.content.res.ColorStateList.valueOf(color);
    }

    /**
     * XML로 적은 상태별 색(res/color의 selector)을 읽는다. 항목마다 색 하나와 조건들(눌림, 켜짐
     * 등)이 있다. 색에 적힌 테마 값은 context의 테마에서 찾는다 (context가 없으면 0이 된다).
     */
    public static android.content.res.ColorStateList colorStates(
            android.content.Context context, int id) {
        final int attrColor = 0x010101a5;
        final int attrAlpha = 0x0101031f;
        XmlBlock parser = XmlBlock.open(id);
        java.util.ArrayList<int[]> states = new java.util.ArrayList<int[]>();
        java.util.ArrayList<Integer> colors = new java.util.ArrayList<Integer>();
        int type;
        while ((type = parser.next()) != XmlBlock.END_DOCUMENT) {
            if (type != XmlBlock.START_TAG || !"item".equals(parser.getName())) {
                continue;
            }
            int count = parser.getAttributeCount();
            int[] spec = new int[count < 0 ? 0 : count];
            int used = 0;
            for (int i = 0; i < count; i++) {
                int name = parser.getAttributeNameResource(i);
                // 안드로이드의 상태 속성만 조건이다 (앱이 만든 속성은 조건이 아니다).
                if (name == attrColor || name == attrAlpha || (name >>> 24) != 0x01) {
                    continue;
                }
                spec[used++] = parser.getAttributeBooleanValue(i, false) ? name : -name;
            }
            int color = 0;
            float alpha = 1.0f;
            if (context != null) {
                android.content.res.TypedArray values =
                        context.obtainStyledAttributes(parser, new int[] {attrColor, attrAlpha});
                color = values.getColor(0, 0);
                alpha = values.getFloat(1, 1.0f);
                values.recycle();
            } else {
                color = parser.getAttributeIntValue(
                        "http://schemas.android.com/apk/res/android", "color", 0);
            }
            if (alpha < 1.0f) {
                int opacity = Math.round((color >>> 24) * Math.max(0.0f, alpha));
                color = (color & 0x00ffffff) | (opacity << 24);
            }
            states.add(java.util.Arrays.copyOf(spec, used));
            colors.add(Integer.valueOf(color));
        }
        int[][] specs = new int[states.size()][];
        int[] list = new int[colors.size()];
        for (int i = 0; i < list.length; i++) {
            specs[i] = states.get(i);
            list[i] = colors.get(i).intValue();
        }
        return new android.content.res.ColorStateList(specs, list);
    }

    // ---- 소리 (런타임의 믹서) ----

    /** 새 목소리. stream이면 계속 이어 붙이는 것, 아니면 한 번 담아 두는 것. 실패하면 0. */
    public static native int audioNew(int rate, int channels, boolean stream);

    /** 같은 소리를 함께 쓰는 새 목소리. */
    public static native int audioShare(int voice);

    public static native void audioWrite(int voice, short[] data, int offset, int count);

    public static native void audioWriteBytes(
            int voice, byte[] data, int offset, int count, boolean eightBit);

    public static native void audioPlay(int voice);

    /** 멈춘다. rewind면 처음으로 되감는다. */
    public static native void audioStop(int voice, boolean rewind);

    public static native void audioRelease(int voice);

    public static native void audioVolume(int voice, float left, float right);

    /** 끝까지 간 뒤 더 되풀이할 횟수. 음수면 끝없이. */
    public static native void audioLoops(int voice, int loops);

    public static native void audioSpeed(int voice, float speed);

    public static native void audioSeek(int voice, int frame);

    public static native boolean audioPlaying(int voice);

    /** 아직 나가지 않은 틀 수. */
    public static native int audioPending(int voice);

    /** what: 0 길이, 1 지금 자리, 2 지금까지 튼 양 (모두 틀 수), 3 빠르기. */
    public static native int audioInfo(int voice, int what);

    /** 소리 파일(WAV, Ogg)을 풀어 담은 새 목소리. 못 풀면 0. */
    public static native int audioDecode(byte[] file);

    public static native float audioMaster();

    public static native void setAudioMaster(float volume);

    /** 앱의 저장 폴더에 있는 파일의 내용. 없거나 못 읽으면 null. */
    public static byte[] readFile(String path) {
        if (path == null) {
            return null;
        }
        try {
            java.io.FileInputStream in = new java.io.FileInputStream(path);
            try {
                java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
                byte[] buffer = new byte[8192];
                int count;
                while ((count = in.read(buffer, 0, buffer.length)) > 0) {
                    out.write(buffer, 0, count);
                }
                return out.toByteArray();
            } finally {
                in.close();
            }
        } catch (java.io.IOException e) {
            return null;
        }
    }

    /** 앱에 든 파일 리소스(res/raw 등)를 가리키는 것. 없으면 null. */
    public static android.content.res.AssetFileDescriptor openRawFd(int id) {
        String path = resourcePath(id);
        byte[] bytes = path == null ? null : apkFile(path);
        return bytes == null ? null : new android.content.res.AssetFileDescriptor(bytes);
    }

    /** 이 컴퓨터의 클립보드에 든 글자. 없으면 null. */
    public static native String clipboard();

    public static native void setClipboard(String text);

    /** 화면(Activity)에 달아 둔 옵션 메뉴. */
    public static native Object activityMenu(android.app.Activity activity);

    public static native void setActivityMenu(android.app.Activity activity, Object menu);

    /** 메뉴 XML(R.menu.*)의 항목들을 메뉴에 넣는다. */
    public static native void inflateMenu(
            android.content.Context context, int menu, android.view.Menu into);

    /** XML로 된 그릴 것(도형, 상태별 묶음, 겹친 장들)을 만든다. 모르는 종류면 null. */
    public static native android.graphics.drawable.Drawable drawableXml(
            android.content.Context context, int id);

    private static final java.util.HashMap<Integer, android.graphics.Bitmap> BITMAPS =
            new java.util.HashMap<Integer, android.graphics.Bitmap>();

    /** 리소스 번호로 그릴 것을 만든다: 그림 파일, XML, 색. 만들 수 없으면 null. */
    public static android.graphics.drawable.Drawable drawable(
            android.content.Context context, int id) {
        if ((id >>> 24) == 0x01) {
            notice("안드로이드 자체의 그림 (번호 0x" + Integer.toHexString(id) + ")");
            return null;
        }
        String path = resourcePath(id);
        if (path == null) {
            Integer color = resourceColor(id);
            return color == null ? null : new android.graphics.drawable.ColorDrawable(color);
        }
        if (path.endsWith(".xml")) {
            return drawableXml(context, id);
        }
        android.graphics.Bitmap bitmap = bitmap(id);
        if (bitmap == null) {
            notice("읽을 수 없는 그림 " + path);
            return null;
        }
        return new android.graphics.drawable.BitmapDrawable(bitmap);
    }

    public static android.graphics.drawable.Drawable colorDrawable(int color) {
        return new android.graphics.drawable.ColorDrawable(color);
    }

    /** XML의 <shape>로 도형을 만든다. gradient가 null이 아니면 색의 흐름으로 칠한다. */
    public static android.graphics.drawable.Drawable makeShape(int shape, boolean solid,
            int color, int[] gradient, int angle, float radius, int strokeWidth,
            int strokeColor, int width, int height) {
        android.graphics.drawable.GradientDrawable made =
                new android.graphics.drawable.GradientDrawable();
        made.setShape(shape);
        if (gradient != null) {
            made.setColors(gradient);
            int turn = ((angle % 360) + 360) % 360;
            made.setOrientation(turn < 45 || turn >= 315
                    ? android.graphics.drawable.GradientDrawable.Orientation.LEFT_RIGHT
                    : turn < 135
                            ? android.graphics.drawable.GradientDrawable.Orientation.BOTTOM_TOP
                            : turn < 225
                                    ? android.graphics.drawable.GradientDrawable.Orientation.RIGHT_LEFT
                                    : android.graphics.drawable.GradientDrawable.Orientation.TOP_BOTTOM);
        } else if (solid) {
            made.setColor(color);
        }
        made.setCornerRadius(radius);
        if (strokeWidth > 0) {
            made.setStroke(strokeWidth, strokeColor);
        }
        made.setSize(width, height);
        return made;
    }

    /** 뷰의 바탕을 뷰 크기의 그림에 그린다 (런타임이 그리기 전에 부른다). */
    public static void drawBackdrop(android.graphics.drawable.Drawable drawable,
            android.graphics.Canvas canvas, int width, int height) {
        drawable.setBounds(0, 0, width, height);
        drawable.draw(canvas);
    }

    /** 뷰가 부모에게 바라는 것을 담은 객체를 만든다. kind 1: LinearLayout, 2: RelativeLayout. */
    public static android.view.ViewGroup.LayoutParams newLayoutParams(int kind, int width,
            int height, float weight, int gravity, int[] margins, int[] rules) {
        android.view.ViewGroup.MarginLayoutParams made;
        if (kind == 1) {
            android.widget.LinearLayout.LayoutParams linear =
                    new android.widget.LinearLayout.LayoutParams(width, height, weight);
            linear.gravity = gravity == 0 ? -1 : gravity;
            made = linear;
        } else if (kind == 2) {
            android.widget.RelativeLayout.LayoutParams relative =
                    new android.widget.RelativeLayout.LayoutParams(width, height);
            for (int i = 0; i < rules.length; i++) {
                if (rules[i] != 0) {
                    relative.addRule(i, rules[i]);
                }
            }
            made = relative;
        } else {
            made = new android.widget.FrameLayout.LayoutParams(width, height,
                    gravity == 0 ? -1 : gravity);
        }
        made.setMargins(margins[0], margins[1], margins[2], margins[3]);
        return made;
    }

    /**
     * 목록의 항목 하나를 만든다. 안드로이드 자체의 화면(android.R.layout.simple_list_item_1
     * 등)은 메아리에 없어서 비슷한 모습으로 직접 만든다.
     */
    public static android.view.View inflateRow(android.content.Context context, int layout) {
        if ((layout >>> 24) != 0x01) {
            return inflate(context, layout);
        }
        boolean choice = layout == 0x0109000f || layout == 0x01090010 || layout == 0x01090005
                || layout == 0x01090012 || layout == 0x01090013;
        if (layout == 0x01090004) {
            android.widget.LinearLayout two = new android.widget.LinearLayout(context);
            two.setOrientation(android.widget.LinearLayout.VERTICAL);
            two.setPadding(12, 8, 12, 8);
            android.widget.TextView first = new android.widget.TextView(context);
            first.setId(0x01020014);
            android.widget.TextView second = new android.widget.TextView(context);
            second.setId(0x01020015);
            second.setTextSize(14);
            second.setTextColor(dimTextColor());
            two.addView(first);
            two.addView(second);
            return two;
        }
        android.widget.TextView row;
        if (choice) {
            android.widget.CheckedTextView checked = new android.widget.CheckedTextView(context);
            checked.setRound(layout == 0x0109000f || layout == 0x01090012);
            row = checked;
        } else {
            row = new android.widget.TextView(context);
        }
        row.setId(0x01020014);
        boolean small = layout == 0x01090008;
        row.setPadding(small ? 6 : 12, small ? 8 : 12, choice ? 40 : 12, small ? 8 : 12);
        row.setGravity(0x13);
        return row;
    }

    /** 켜짐·꺼짐 표시를 그린다: 네모(체크박스)나 동그라미(라디오 버튼). */
    public static void drawMark(android.graphics.Canvas canvas, float left, float top,
            float size, boolean checked, boolean round, boolean enabled) {
        android.graphics.Paint paint =
                new android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG);
        int on = enabled ? accentColor() : dimTextColor();
        paint.setColor(checked ? on : dimTextColor());
        float middleX = left + size / 2;
        float middleY = top + size / 2;
        if (round) {
            paint.setStyle(android.graphics.Paint.Style.STROKE);
            paint.setStrokeWidth(2);
            canvas.drawCircle(middleX, middleY, size / 2 - 1, paint);
            if (checked) {
                paint.setStyle(android.graphics.Paint.Style.FILL);
                canvas.drawCircle(middleX, middleY, size / 4, paint);
            }
            return;
        }
        if (!checked) {
            paint.setStyle(android.graphics.Paint.Style.STROKE);
            paint.setStrokeWidth(2);
            canvas.drawRect(left + 1, top + 1, left + size - 1, top + size - 1, paint);
            return;
        }
        paint.setStyle(android.graphics.Paint.Style.FILL);
        canvas.drawRect(left, top, left + size, top + size, paint);
        paint.setColor(panelColor());
        paint.setStyle(android.graphics.Paint.Style.STROKE);
        paint.setStrokeWidth(2.5f);
        canvas.drawLine(left + size * 0.22f, top + size * 0.52f,
                left + size * 0.42f, top + size * 0.72f, paint);
        canvas.drawLine(left + size * 0.42f, top + size * 0.72f,
                left + size * 0.80f, top + size * 0.30f, paint);
    }

    /** 버튼 바탕의 색. */
    public static int buttonColor() {
        return darkTheme() ? 0xFF5A5A5A : 0xFFE0E0E0;
    }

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
