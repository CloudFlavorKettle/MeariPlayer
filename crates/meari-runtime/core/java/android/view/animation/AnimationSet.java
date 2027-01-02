/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 여러 움직임의 묶음. 걸리는 시간은 가장 긴 것을 따른다. 메아리는 옛 방식의 움직임을 그리지 않는다: 알림만 제때 온다. */
public class AnimationSet extends Animation {
    private final java.util.ArrayList<Animation> animations = new java.util.ArrayList<Animation>();

    public AnimationSet(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    public AnimationSet(boolean shareInterpolator) {
    }

    public void addAnimation(Animation a) {
        animations.add(a);
        long total = a.getStartOffset() + a.getDuration();
        if (total > getDuration()) {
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
}
