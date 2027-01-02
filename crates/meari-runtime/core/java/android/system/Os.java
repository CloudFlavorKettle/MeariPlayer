/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.system;

import java.io.File;

/**
 * 운영체제에 바로 묻는 창구. 메아리에는 리눅스가 없다: 파일의 종류 묻기(stat)만 앱 폴더 안의
 * 파일에 대해 답하고, 나머지는 그 기능이 없을 때의 실패로 답한다.
 */
public final class Os {
    private Os() {
    }

    public static StructStat stat(String path) throws ErrnoException {
        File file = new File(path);
        if (!file.exists()) {
            throw new ErrnoException("stat", OsConstants.ENOENT);
        }
        int mode = (file.isDirectory() ? OsConstants.S_IFDIR : OsConstants.S_IFREG) | 0600;
        long seconds = file.lastModified() / 1000;
        return new StructStat(0, 0, mode, 1, 0, 0, 0, file.length(), seconds, seconds, seconds,
                4096, (file.length() + 511) / 512);
    }

    public static StructStat lstat(String path) throws ErrnoException {
        return stat(path);
    }

    /** 바로 가기가 가리키는 곳: 메아리의 앱 폴더에는 바로 가기가 없다. */
    public static String readlink(String path) throws ErrnoException {
        throw new ErrnoException("readlink", OsConstants.EINVAL);
    }

    public static int gettid() {
        return 1;
    }

    public static int getpid() {
        return 1;
    }

    public static int getuid() {
        return 10000;
    }

    public static String getenv(String name) {
        return System.getenv(name);
    }
}
