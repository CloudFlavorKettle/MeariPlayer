/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.Rect;

/** 여러 장을 차례로 겹쳐 그리는 것. 장마다 가장자리에서 들여 그릴 수 있다. */
public class LayerDrawable extends Drawable {
    private final Drawable[] layers;
    private final int[][] insets;
    private final int[] ids;

    public LayerDrawable(Drawable[] layers) {
        this.layers = layers;
        this.insets = new int[layers.length][4];
        this.ids = new int[layers.length];
    }

    public int getNumberOfLayers() {
        return layers.length;
    }

    public Drawable getDrawable(int index) {
        return layers[index];
    }

    public void setId(int index, int id) {
        ids[index] = id;
    }

    public int getId(int index) {
        return ids[index];
    }

    public Drawable findDrawableByLayerId(int id) {
        for (int i = 0; i < layers.length; i++) {
            if (ids[i] == id) {
                return layers[i];
            }
        }
        return null;
    }

    public void setLayerInset(int index, int left, int top, int right, int bottom) {
        insets[index] = new int[] {left, top, right, bottom};
    }

    @Override
    public int getIntrinsicWidth() {
        int width = -1;
        for (int i = 0; i < layers.length; i++) {
            if (layers[i] != null && layers[i].getIntrinsicWidth() >= 0) {
                width = Math.max(width,
                        layers[i].getIntrinsicWidth() + insets[i][0] + insets[i][2]);
            }
        }
        return width;
    }

    @Override
    public int getIntrinsicHeight() {
        int height = -1;
        for (int i = 0; i < layers.length; i++) {
            if (layers[i] != null && layers[i].getIntrinsicHeight() >= 0) {
                height = Math.max(height,
                        layers[i].getIntrinsicHeight() + insets[i][1] + insets[i][3]);
            }
        }
        return height;
    }

    @Override
    public void draw(Canvas canvas) {
        Rect bounds = getBounds();
        for (int i = 0; i < layers.length; i++) {
            if (layers[i] != null) {
                layers[i].setBounds(bounds.left + insets[i][0], bounds.top + insets[i][1],
                        bounds.right - insets[i][2], bounds.bottom - insets[i][3]);
                layers[i].draw(canvas);
            }
        }
    }
}
