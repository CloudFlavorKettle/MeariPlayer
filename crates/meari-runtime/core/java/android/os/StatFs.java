/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/**
 * 저장소의 남은 자리를 묻는 것. 메아리는 이 컴퓨터의 디스크를 앱에 보여 주지 않는다: 언제나
 * 넉넉하다고 답한다 (전체 64GB, 남은 것 32GB).
 */
public class StatFs {
    private static final long BLOCK = 4096;
    private static final long TOTAL = (64L << 30) / BLOCK;
    private static final long FREE = (32L << 30) / BLOCK;

    public StatFs(String path) {
        if (path == null) {
            throw new IllegalArgumentException("path must not be null");
        }
    }

    public void restat(String path) {
    }

    public int getBlockSize() {
        return (int) BLOCK;
    }

    public long getBlockSizeLong() {
        return BLOCK;
    }

    public int getBlockCount() {
        return (int) TOTAL;
    }

    public long getBlockCountLong() {
        return TOTAL;
    }

    public int getFreeBlocks() {
        return (int) FREE;
    }

    public long getFreeBlocksLong() {
        return FREE;
    }

    public int getAvailableBlocks() {
        return (int) FREE;
    }

    public long getAvailableBlocksLong() {
        return FREE;
    }

    public long getFreeBytes() {
        return FREE * BLOCK;
    }

    public long getAvailableBytes() {
        return FREE * BLOCK;
    }

    public long getTotalBytes() {
        return TOTAL * BLOCK;
    }
}
