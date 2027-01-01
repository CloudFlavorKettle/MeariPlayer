/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.res;

import dev.meari.android.Host;
import java.io.ByteArrayInputStream;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStream;

/** 앱에 함께 든 파일들(APK의 assets 폴더)을 읽는다. */
public final class AssetManager {
    public static final int ACCESS_UNKNOWN = 0;
    public static final int ACCESS_RANDOM = 1;
    public static final int ACCESS_STREAMING = 2;
    public static final int ACCESS_BUFFER = 3;

    public InputStream open(String fileName) throws IOException {
        byte[] bytes = Host.apkFile("assets/" + fileName);
        if (bytes == null) {
            throw new FileNotFoundException(fileName);
        }
        return new ByteArrayInputStream(bytes);
    }

    public InputStream open(String fileName, int accessMode) throws IOException {
        return open(fileName);
    }

    public AssetFileDescriptor openFd(String fileName) throws IOException {
        byte[] bytes = Host.apkFile("assets/" + fileName);
        if (bytes == null) {
            throw new FileNotFoundException(fileName);
        }
        return new AssetFileDescriptor(bytes);
    }

    /** 폴더 안의 이름들. 폴더가 없으면 빈 배열. */
    public String[] list(String path) throws IOException {
        return Host.apkList(path.length() == 0 ? "assets" : "assets/" + path);
    }

    public void close() {
    }
}
