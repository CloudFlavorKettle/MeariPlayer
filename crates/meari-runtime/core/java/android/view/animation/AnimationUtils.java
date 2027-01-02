/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.util.AttributeSet;
import dev.meari.android.Host;
import org.xmlpull.v1.XmlPullParser;

/** 움직임을 리소스에서 읽는 도구. */
public class AnimationUtils {
    /**
     * res/anim의 XML을 읽는다: alpha, translate, scale, rotate와 그 묶음(set). 빠르기
     * 곡선(interpolator 속성)은 읽지 않는다: 언제나 천천히 시작해 천천히 끝난다.
     */
    public static Animation loadAnimation(android.content.Context context, int id) {
        try {
            XmlPullParser parser = context.getResources().getAnimation(id);
            Animation found = read(context, parser, null);
            if (found != null) {
                return found;
            }
        } catch (Exception e) {
            // 아래에서 알린다.
        }
        Host.notice("AnimationUtils.loadAnimation (읽지 못한 움직임: 빈 움직임을 줍니다)");
        return new AlphaAnimation(1.0f, 1.0f);
    }

    private static Animation read(android.content.Context context, XmlPullParser parser,
            AnimationSet parent) throws Exception {
        Animation first = null;
        int depth = parser.getDepth();
        int type;
        while ((type = parser.next()) != XmlPullParser.END_DOCUMENT) {
            if (type == XmlPullParser.END_TAG && parser.getDepth() <= depth) {
                break;
            }
            if (type != XmlPullParser.START_TAG) {
                continue;
            }
            AttributeSet attrs = (AttributeSet) parser;
            String name = parser.getName();
            Animation made;
            if ("set".equals(name)) {
                AnimationSet set = new AnimationSet(context, attrs);
                read(context, parser, set);
                made = set;
            } else if ("alpha".equals(name)) {
                made = new AlphaAnimation(context, attrs);
            } else if ("translate".equals(name)) {
                made = new TranslateAnimation(context, attrs);
            } else if ("scale".equals(name)) {
                made = new ScaleAnimation(context, attrs);
            } else if ("rotate".equals(name)) {
                made = new RotateAnimation(context, attrs);
            } else {
                Host.notice("AnimationUtils.loadAnimation <" + name + ">");
                continue;
            }
            if (parent != null) {
                parent.addAnimation(made);
            }
            if (first == null) {
                first = made;
            }
        }
        return first;
    }

    public static Interpolator loadInterpolator(android.content.Context context, int id) {
        return new AccelerateDecelerateInterpolator();
    }

    public static long currentAnimationTimeMillis() {
        return android.os.SystemClock.uptimeMillis();
    }
}
