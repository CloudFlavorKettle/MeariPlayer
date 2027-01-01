/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.res;

/** 뷰의 상태에 따라 달라지는 색의 묶음. 메아리는 평소의 색 하나만 쓴다. */
public class ColorStateList {
    private final int[][] states;
    private final int[] colors;

    public ColorStateList(int[][] states, int[] colors) {
        this.states = states;
        this.colors = colors;
    }

    public static ColorStateList valueOf(int color) {
        return new ColorStateList(new int[][] {new int[0]}, new int[] {color});
    }

    public int getDefaultColor() {
        // 조건 없는 항목이 평소의 색이다. 없으면 마지막 항목.
        for (int i = 0; i < colors.length; i++) {
            if (states[i] == null || states[i].length == 0) {
                return colors[i];
            }
        }
        return colors.length == 0 ? 0 : colors[colors.length - 1];
    }

    public int getColorForState(int[] stateSet, int defaultColor) {
        return colors.length == 0 ? defaultColor : getDefaultColor();
    }

    public boolean isStateful() {
        return colors.length > 1;
    }
}
