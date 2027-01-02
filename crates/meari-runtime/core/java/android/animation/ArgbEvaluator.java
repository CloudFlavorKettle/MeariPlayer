/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

/** 두 색 사이의 색. 빛의 세기로 바꿔 섞은 뒤 되돌린다 (폰과 같은 방식). */
public class ArgbEvaluator implements TypeEvaluator {
    private static final ArgbEvaluator INSTANCE = new ArgbEvaluator();

    public static ArgbEvaluator getInstance() {
        return INSTANCE;
    }

    public Object evaluate(float fraction, Object startValue, Object endValue) {
        return Integer.valueOf(mix(fraction, ((Integer) startValue).intValue(),
                ((Integer) endValue).intValue()));
    }

    static int mix(float fraction, int start, int end) {
        float startA = ((start >> 24) & 0xff) / 255.0f;
        float startR = linear(((start >> 16) & 0xff) / 255.0f);
        float startG = linear(((start >> 8) & 0xff) / 255.0f);
        float startB = linear((start & 0xff) / 255.0f);
        float endA = ((end >> 24) & 0xff) / 255.0f;
        float endR = linear(((end >> 16) & 0xff) / 255.0f);
        float endG = linear(((end >> 8) & 0xff) / 255.0f);
        float endB = linear((end & 0xff) / 255.0f);
        float a = startA + fraction * (endA - startA);
        float r = curved(startR + fraction * (endR - startR));
        float g = curved(startG + fraction * (endG - startG));
        float b = curved(startB + fraction * (endB - startB));
        return Math.round(a * 255.0f) << 24 | Math.round(r * 255.0f) << 16
                | Math.round(g * 255.0f) << 8 | Math.round(b * 255.0f);
    }

    private static float linear(float value) {
        return (float) Math.pow(value, 2.2);
    }

    private static float curved(float value) {
        return (float) Math.pow(value, 1.0 / 2.2);
    }
}
