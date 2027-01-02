/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/**
 * 점마다 색을 정하는 것 (Paint.setShader). 색의 흐름 셋(곧은, 둥근, 도는)은 도형을 칠할 때
 * 그려진다. 그림으로 칠하기(BitmapShader)와 글자에는 쓰이지 않는다.
 */
public class Shader {
    public enum TileMode { CLAMP, REPEAT, MIRROR }

    /** 종류: 0 그리지 못하는 것, 1 곧은 흐름, 2 둥근 흐름, 3 도는 흐름. 런타임이 읽는다. */
    int kind;
    /** 곧은 흐름은 (x0, y0, x1, y1), 둥근 흐름은 (가운데 x, y, 반지름), 도는 흐름은 (가운데 x, y). */
    float[] coords;
    int[] colors;
    /** 색마다의 자리(0~1). null이면 같은 간격이다. */
    float[] stops;
    /** 끝을 넘은 곳: 0 끝 색 그대로, 1 되풀이, 2 뒤집어 되풀이. */
    int tile;
    /** 앱이 건 변환 (a, b, c, d, e, f). 없으면 null. */
    float[] local;

    public Shader() {
    }

    void gradient(int kind, float[] coords, int[] colors, float[] stops, TileMode tile) {
        if (colors == null || colors.length < 2) {
            throw new IllegalArgumentException("needs >= 2 number of colors");
        }
        if (stops != null && stops.length != colors.length) {
            throw new IllegalArgumentException("color and position arrays must be of equal length");
        }
        this.kind = kind;
        this.coords = coords;
        this.colors = colors.clone();
        this.stops = stops == null ? null : stops.clone();
        this.tile = tile == null ? 0 : tile.ordinal();
    }

    public boolean getLocalMatrix(Matrix localM) {
        if (local == null) {
            localM.reset();
            return false;
        }
        localM.setValues(new float[] {local[0], local[2], local[4], local[1], local[3], local[5],
                0f, 0f, 1f});
        return true;
    }

    public void setLocalMatrix(Matrix localM) {
        if (localM == null || localM.isIdentity()) {
            local = null;
            return;
        }
        float[] values = new float[9];
        localM.getValues(values);
        local = new float[] {values[0], values[3], values[1], values[4], values[2], values[5]};
    }
}
