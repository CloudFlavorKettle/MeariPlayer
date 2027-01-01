/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

import dev.meari.android.Host;
import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;

/** 그림 파일(PNG)을 읽어 Bitmap으로 만든다. */
public class BitmapFactory {
    public static class Options {
        public boolean inJustDecodeBounds;
        public int inSampleSize;
        public boolean inScaled = true;
        public boolean inMutable;
        public boolean inDither;
        public boolean inPurgeable;
        public boolean inInputShareable;
        public int inDensity;
        public int inTargetDensity;
        public Bitmap.Config inPreferredConfig = Bitmap.Config.ARGB_8888;
        public int outWidth;
        public int outHeight;
        public String outMimeType;
    }

    private static Bitmap finish(Bitmap bitmap, Options options) {
        if (bitmap == null || options == null) {
            return bitmap;
        }
        options.outWidth = bitmap.getWidth();
        options.outHeight = bitmap.getHeight();
        if (options.inJustDecodeBounds) {
            return null;
        }
        // 작게 읽어 달라는 부탁: 읽은 뒤에 줄인다.
        if (options.inSampleSize > 1) {
            int width = Math.max(1, bitmap.getWidth() / options.inSampleSize);
            int height = Math.max(1, bitmap.getHeight() / options.inSampleSize);
            return Bitmap.createScaledBitmap(bitmap, width, height, true);
        }
        return bitmap;
    }

    public static Bitmap decodeByteArray(byte[] data, int offset, int length) {
        return decodeByteArray(data, offset, length, null);
    }

    public static Bitmap decodeByteArray(byte[] data, int offset, int length, Options options) {
        if (data == null || offset < 0 || length < 0 || offset + length > data.length) {
            throw new ArrayIndexOutOfBoundsException();
        }
        byte[] part = data;
        if (offset != 0 || length != data.length) {
            part = new byte[length];
            System.arraycopy(data, offset, part, 0, length);
        }
        return finish(Host.decodeImage(part), options);
    }

    public static Bitmap decodeStream(InputStream stream) {
        return decodeStream(stream, null, null);
    }

    public static Bitmap decodeStream(InputStream stream, Rect outPadding, Options options) {
        if (stream == null) {
            return null;
        }
        try {
            ByteArrayOutputStream all = new ByteArrayOutputStream();
            byte[] buffer = new byte[8192];
            for (int count; (count = stream.read(buffer)) > 0; ) {
                all.write(buffer, 0, count);
            }
            return finish(Host.decodeImage(all.toByteArray()), options);
        } catch (IOException e) {
            return null;
        }
    }

    public static Bitmap decodeResource(android.content.res.Resources resources, int id) {
        return decodeResource(resources, id, null);
    }

    public static Bitmap decodeResource(
            android.content.res.Resources resources, int id, Options options) {
        String path = Host.resourcePath(id);
        byte[] bytes = path == null ? null : Host.apkFile(path);
        return bytes == null ? null : finish(Host.decodeImage(bytes), options);
    }

    public static Bitmap decodeFile(String pathName) {
        return decodeFile(pathName, null);
    }

    public static Bitmap decodeFile(String pathName, Options options) {
        try {
            InputStream stream = new java.io.FileInputStream(pathName);
            try {
                return decodeStream(stream, null, options);
            } finally {
                stream.close();
            }
        } catch (IOException e) {
            return null;
        }
    }
}
