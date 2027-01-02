/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/** 바뀌지 않는 글의 줄 모양. 줄은 줄 바꿈 글자로만 나눈다 (Layout의 설명). */
public class StaticLayout extends Layout {
    public StaticLayout(
            CharSequence source, TextPaint paint, int width, Alignment align, float spacingMult,
            float spacingAdd, boolean includePad) {
        super(source, paint, width, align, spacingMult, spacingAdd);
    }

    public StaticLayout(
            CharSequence source, int bufStart, int bufEnd, TextPaint paint, int outerWidth,
            Alignment align, float spacingMult, float spacingAdd, boolean includePad) {
        super(source.subSequence(bufStart, bufEnd), paint, outerWidth, align, spacingMult,
                spacingAdd);
    }

    public StaticLayout(
            CharSequence source, int bufStart, int bufEnd, TextPaint paint, int outerWidth,
            Alignment align, float spacingMult, float spacingAdd, boolean includePad,
            TextUtils.TruncateAt ellipsize, int ellipsizedWidth) {
        super(source.subSequence(bufStart, bufEnd), paint, outerWidth, align, spacingMult,
                spacingAdd);
    }

    /** 모양을 하나씩 정해 만드는 것. 줄 수 한도, 줄임표, 낱말 나누기 방식은 받기만 한다. */
    public static final class Builder {
        private final CharSequence text;
        private final TextPaint paint;
        private final int width;
        private Alignment alignment = Alignment.ALIGN_NORMAL;
        private float spacingMult = 1.0f;
        private float spacingAdd;

        private Builder(CharSequence text, TextPaint paint, int width) {
            this.text = text;
            this.paint = paint;
            this.width = width;
        }

        public static Builder obtain(
                CharSequence source, int start, int end, TextPaint paint, int width) {
            return new Builder(source.subSequence(start, end), paint, width);
        }

        public Builder setAlignment(Alignment alignment) {
            this.alignment = alignment;
            return this;
        }

        public Builder setLineSpacing(float spacingAdd, float spacingMult) {
            this.spacingAdd = spacingAdd;
            this.spacingMult = spacingMult;
            return this;
        }

        public Builder setTextDirection(TextDirectionHeuristic textDir) {
            return this;
        }

        public Builder setIncludePad(boolean includePad) {
            return this;
        }

        public Builder setMaxLines(int maxLines) {
            return this;
        }

        public Builder setEllipsize(TextUtils.TruncateAt ellipsize) {
            return this;
        }

        public Builder setEllipsizedWidth(int ellipsizedWidth) {
            return this;
        }

        public Builder setBreakStrategy(int breakStrategy) {
            return this;
        }

        public Builder setHyphenationFrequency(int hyphenationFrequency) {
            return this;
        }

        public Builder setIndents(int[] leftIndents, int[] rightIndents) {
            return this;
        }

        public StaticLayout build() {
            return new StaticLayout(text, paint, width, alignment, spacingMult, spacingAdd, false);
        }
    }
}
