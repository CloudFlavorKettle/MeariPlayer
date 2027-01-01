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
    /** 장마다 정해 둔 크기(없으면 -1)와 놓을 자리(Gravity. 0이면 꽉 채움). */
    private final int[][] boxes;

    public LayerDrawable(Drawable[] layers) {
        this.layers = layers;
        this.insets = new int[layers.length][4];
        this.ids = new int[layers.length];
        this.boxes = new int[layers.length][];
        for (int i = 0; i < layers.length; i++) {
            boxes[i] = new int[] {-1, -1, 0};
        }
    }

    public void setLayerSize(int index, int width, int height) {
        boxes[index][0] = width;
        boxes[index][1] = height;
    }

    public void setLayerGravity(int index, int gravity) {
        boxes[index][2] = gravity;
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
                int left = bounds.left + insets[i][0];
                int top = bounds.top + insets[i][1];
                int right = bounds.right - insets[i][2];
                int bottom = bounds.bottom - insets[i][3];
                int gravity = boxes[i][2];
                // 크기나 자리가 정해진 장은 그 크기로, 정해진 쪽에 (없으면 가운데) 놓는다.
                int width = boxes[i][0] >= 0 ? boxes[i][0]
                        : gravity != 0 && (gravity & 7) != 7 ? layers[i].getIntrinsicWidth() : -1;
                int height = boxes[i][1] >= 0 ? boxes[i][1]
                        : gravity != 0 && (gravity & 0x70) != 0x70
                                ? layers[i].getIntrinsicHeight() : -1;
                if (width >= 0 && width < right - left) {
                    int side = gravity & 7;
                    left = side == 3 ? left : side == 5 ? right - width
                            : left + (right - left - width) / 2;
                    right = left + width;
                }
                if (height >= 0 && height < bottom - top) {
                    int side = gravity & 0x70;
                    top = side == 0x30 ? top : side == 0x50 ? bottom - height
                            : top + (bottom - top - height) / 2;
                    bottom = top + height;
                }
                layers[i].setBounds(left, top, right, bottom);
                layers[i].draw(canvas);
            }
        }
    }
}
