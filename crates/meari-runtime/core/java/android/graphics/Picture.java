/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/**
 * 그리는 일을 적어 두었다가 다시 그리는 것. 메아리는 일을 적지 않고 그 크기의 그림에 바로
 * 그려 두었다가 그 그림을 그린다 (그래서 늘여 그리면 거칠고, 글자는 따라가지 않는다).
 */
public class Picture {
    private Bitmap bitmap;

    public Picture() {
    }

    public Picture(Picture src) {
        if (src != null && src.bitmap != null) {
            bitmap = Bitmap.createBitmap(src.bitmap);
        }
    }

    public Canvas beginRecording(int width, int height) {
        bitmap = Bitmap.createBitmap(Math.max(1, width), Math.max(1, height),
                Bitmap.Config.ARGB_8888);
        return new Canvas(bitmap);
    }

    public void endRecording() {
    }

    public int getWidth() {
        return bitmap == null ? 0 : bitmap.getWidth();
    }

    public int getHeight() {
        return bitmap == null ? 0 : bitmap.getHeight();
    }

    public void draw(Canvas canvas) {
        if (bitmap != null) {
            canvas.drawBitmap(bitmap, 0, 0, null);
        }
    }

    /** 그려 둔 그림 (Canvas.drawPicture가 쓴다). */
    public Bitmap recorded() {
        return bitmap;
    }
}
