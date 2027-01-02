/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileNotFoundException;
import java.io.FileOutputStream;
import java.io.IOException;

/**
 * 쓰다가 끊겨도 옛 내용이 남는 파일: 쓰기 전에 옛 파일을 "이름.bak"으로 옮겨 두고, 다 쓰면 그것을
 * 지운다. 쓰다 만 것은 버리고 옛 파일을 되돌린다.
 */
public class AtomicFile {
    private final File baseName;
    private final File backupName;

    public AtomicFile(File baseName) {
        this.baseName = baseName;
        this.backupName = new File(baseName.getPath() + ".bak");
    }

    public File getBaseFile() {
        return baseName;
    }

    public void delete() {
        baseName.delete();
        backupName.delete();
    }

    public FileOutputStream startWrite() throws IOException {
        if (baseName.exists()) {
            if (!backupName.exists()) {
                if (!baseName.renameTo(backupName)) {
                    Log.w("AtomicFile", "Couldn't rename file " + baseName + " to backup file " + backupName);
                }
            } else {
                baseName.delete();
            }
        }
        try {
            return new FileOutputStream(baseName);
        } catch (FileNotFoundException e) {
            File parent = baseName.getParentFile();
            if (parent == null || !parent.mkdirs()) {
                throw new IOException("Couldn't create directory " + baseName);
            }
            return new FileOutputStream(baseName);
        }
    }

    public void finishWrite(FileOutputStream str) {
        if (str != null) {
            try {
                str.close();
                backupName.delete();
            } catch (IOException e) {
                Log.w("AtomicFile", "finishWrite: Got exception:", e);
            }
        }
    }

    public void failWrite(FileOutputStream str) {
        if (str != null) {
            try {
                str.close();
                baseName.delete();
                backupName.renameTo(baseName);
            } catch (IOException e) {
                Log.w("AtomicFile", "failWrite: Got exception:", e);
            }
        }
    }

    public FileInputStream openRead() throws FileNotFoundException {
        if (backupName.exists()) {
            baseName.delete();
            backupName.renameTo(baseName);
        }
        return new FileInputStream(baseName);
    }

    public byte[] readFully() throws IOException {
        FileInputStream stream = openRead();
        try {
            java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream();
            byte[] buffer = new byte[4096];
            int n;
            while ((n = stream.read(buffer)) > 0) {
                out.write(buffer, 0, n);
            }
            return out.toByteArray();
        } finally {
            stream.close();
        }
    }
}
