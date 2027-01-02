/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 여러 움직임을 한꺼번에 돌리는 묶음. */
public class AnimationSet extends Animation {
    private final java.util.ArrayList<Animation> animations = new java.util.ArrayList<Animation>();

    public AnimationSet(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    public AnimationSet(boolean shareInterpolator) {
    }

    public void addAnimation(Animation a) {
        animations.add(a);
        long total = a.computeDurationHint();
        if (total > super.getDuration()) {
            super.setDuration(total);
        }
    }

    public java.util.List<Animation> getAnimations() {
        return animations;
    }

    public void setDuration(long durationMillis) {
        super.setDuration(durationMillis);
        for (int i = 0; i < animations.size(); i++) {
            animations.get(i).setDuration(durationMillis);
        }
    }

    public long getDuration() {
        long longest = 0;
        for (int i = 0; i < animations.size(); i++) {
            longest = Math.max(longest, animations.get(i).computeDurationHint());
        }
        return longest;
    }

    public long computeDurationHint() {
        return getStartOffset() + getDuration();
    }

    // 묶음의 시간은 그대로 흐르고(빠르기 곡선 없이), 안의 것들이 저마다 자기 때를 셈한다.
    boolean shapeAfter(long elapsed, float[] shape, int width, int height, int parentWidth,
            int parentHeight) {
        long local = elapsed - getStartOffset();
        if (local < 0) {
            local = 0;
        }
        boolean any = animations.isEmpty();
        boolean keep = getFillAfter();
        // 나중에 더한 것이 먼저 걸린다 (폰과 같은 차례).
        for (int i = animations.size() - 1; i >= 0; i--) {
            if (keep) {
                animations.get(i).setFillAfter(true);
            }
            if (animations.get(i).shapeAfter(local, shape, width, height, parentWidth,
                    parentHeight)) {
                any = true;
            }
        }
        return any;
    }
}
