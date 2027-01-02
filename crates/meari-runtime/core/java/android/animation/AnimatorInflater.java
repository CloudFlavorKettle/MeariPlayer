/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

import android.content.Context;
import android.content.res.Resources;
import android.util.AttributeSet;
import dev.meari.android.Host;
import java.util.ArrayList;
import org.xmlpull.v1.XmlPullParser;

/**
 * 움직임을 리소스(res/animator)에서 읽는다: objectAnimator, animator, set. 값은 수·색·크기만
 * 읽는다 (경로를 따라 움직이기 pathData, 여러 값 묶음 propertyValuesHolder, 빠르기 곡선은 없다).
 * 상태별 움직임(selector)은 빈 것을 준다.
 */
public class AnimatorInflater {
    private static final String NS = "http://schemas.android.com/apk/res/android";

    public static Animator loadAnimator(Context context, int id) throws Resources.NotFoundException {
        try {
            XmlPullParser parser = context.getResources().getAnimation(id);
            Animator found = read(context, parser, null);
            if (found != null) {
                return found;
            }
        } catch (Resources.NotFoundException e) {
            throw e;
        } catch (Exception e) {
            // 아래에서 알린다.
        }
        Host.notice("AnimatorInflater.loadAnimator (읽지 못한 움직임: 빈 움직임을 줍니다)");
        return ValueAnimator.ofFloat(0f, 1f);
    }

    public static StateListAnimator loadStateListAnimator(Context context, int id)
            throws Resources.NotFoundException {
        Host.notice("AnimatorInflater.loadStateListAnimator (상태별 움직임 없음)");
        return new StateListAnimator();
    }

    private static Animator read(Context context, XmlPullParser parser, ArrayList<Animator> into)
            throws Exception {
        Animator first = null;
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
            Animator made;
            if ("set".equals(name)) {
                AnimatorSet set = new AnimatorSet();
                // ordering: 0 함께(기본), 1 차례로.
                boolean sequentially = attrs.getAttributeIntValue(NS, "ordering", 0) == 1;
                ArrayList<Animator> children = new ArrayList<Animator>();
                read(context, parser, children);
                Animator[] items = children.toArray(new Animator[children.size()]);
                if (sequentially) {
                    set.playSequentially(items);
                } else {
                    set.playTogether(items);
                }
                made = set;
            } else if ("objectAnimator".equals(name)) {
                ObjectAnimator animator = new ObjectAnimator();
                String property = attrs.getAttributeValue(NS, "propertyName");
                if (property != null) {
                    animator.setPropertyName(property);
                }
                fill(context, animator, attrs);
                made = animator;
            } else if ("animator".equals(name)) {
                ValueAnimator animator = new ValueAnimator();
                fill(context, animator, attrs);
                made = animator;
            } else {
                Host.notice("AnimatorInflater.loadAnimator <" + name + ">");
                continue;
            }
            if (into != null) {
                into.add(made);
            }
            if (first == null) {
                first = made;
            }
        }
        return first;
    }

    /** 값 하나: 수, 색("#…"), 크기("16.0dip"), 또는 그런 것을 가리키는 리소스("@번호"). */
    private static Float number(Context context, String text, boolean[] isColor) {
        if (text == null || text.length() == 0) {
            return null;
        }
        try {
            if (text.charAt(0) == '#') {
                isColor[0] = true;
                return Float.valueOf((int) Long.parseLong(text.substring(1), 16));
            }
            if (text.charAt(0) == '@') {
                int id = Integer.parseInt(text.substring(1));
                Resources resources = context.getResources();
                String kind = resources.getResourceTypeName(id);
                if ("color".equals(kind)) {
                    isColor[0] = true;
                    return Float.valueOf(resources.getColor(id));
                }
                if ("dimen".equals(kind)) {
                    return Float.valueOf(resources.getDimension(id));
                }
                if ("integer".equals(kind)) {
                    return Float.valueOf(resources.getInteger(id));
                }
                return null;
            }
            int end = text.length();
            while (end > 0 && Character.isLetter(text.charAt(end - 1))) {
                end--;
            }
            return Float.valueOf(text.substring(0, end));
        } catch (RuntimeException e) {
            return null;
        }
    }

    private static void fill(Context context, ValueAnimator animator, AttributeSet attrs) {
        animator.setDuration(attrs.getAttributeIntValue(NS, "duration", 300));
        animator.setStartDelay(attrs.getAttributeIntValue(NS, "startOffset", 0));
        animator.setRepeatCount(attrs.getAttributeIntValue(NS, "repeatCount", 0));
        animator.setRepeatMode(attrs.getAttributeIntValue(NS, "repeatMode", ValueAnimator.RESTART));
        boolean[] color = new boolean[1];
        Float from = number(context, attrs.getAttributeValue(NS, "valueFrom"), color);
        Float to = number(context, attrs.getAttributeValue(NS, "valueTo"), color);
        // valueType: 0 실수(기본), 1 정수. 색은 색으로 섞는다.
        boolean ints = attrs.getAttributeIntValue(NS, "valueType", 0) == 1;
        if (to == null && from == null) {
            return;
        }
        if (color[0]) {
            if (from != null && to != null) {
                animator.setIntValues(from.intValue(), to.intValue());
            } else {
                animator.setIntValues((to != null ? to : from).intValue());
            }
            animator.setEvaluator(new ArgbEvaluator());
        } else if (ints) {
            if (from != null && to != null) {
                animator.setIntValues(from.intValue(), to.intValue());
            } else {
                animator.setIntValues((to != null ? to : from).intValue());
            }
        } else if (from != null && to != null) {
            animator.setFloatValues(from.floatValue(), to.floatValue());
        } else {
            animator.setFloatValues((to != null ? to : from).floatValue());
        }
    }
}
