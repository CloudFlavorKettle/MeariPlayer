/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.provider;

import android.net.Uri;

/**
 * 기기에 든 사진·소리·영상의 목록. 메아리에는 그런 목록이 없어서 폰에서 쓰는 이름(주소)만
 * 있다. 이 주소로 사진을 골라 달라고 해도 아직 고를 수 없다.
 */
public final class MediaStore {
    public static final String AUTHORITY = "media";
    public static final String ACTION_IMAGE_CAPTURE = "android.media.action.IMAGE_CAPTURE";
    public static final String ACTION_VIDEO_CAPTURE = "android.media.action.VIDEO_CAPTURE";
    public static final String EXTRA_OUTPUT = "output";
    public static final String INTENT_ACTION_MEDIA_SEARCH = "android.intent.action.MEDIA_SEARCH";
    public static final String INTENT_ACTION_MUSIC_PLAYER = "android.intent.action.MUSIC_PLAYER";

    private MediaStore() {
    }

    /** 미디어 표들이 함께 쓰는 칸 이름. 메아리에는 미디어 자료가 없어 찾으면 언제나 비어 있다. */
    public interface MediaColumns extends BaseColumns {
        String _ID = "_id";
        String _COUNT = "_count";
        String DATA = "_data";
        String SIZE = "_size";
        String DISPLAY_NAME = "_display_name";
        String TITLE = "title";
        String DATE_ADDED = "date_added";
        String DATE_MODIFIED = "date_modified";
        String MIME_TYPE = "mime_type";
        String WIDTH = "width";
        String HEIGHT = "height";
        String RELATIVE_PATH = "relative_path";
        String IS_PENDING = "is_pending";
        String DURATION = "duration";
        String BUCKET_ID = "bucket_id";
        String BUCKET_DISPLAY_NAME = "bucket_display_name";
        String DATE_TAKEN = "datetaken";
        String ORIENTATION = "orientation";
    }

    public static final class Files {
        private Files() {
        }

        public static Uri getContentUri(String volumeName) {
            return Uri.parse("content://media/" + volumeName + "/file");
        }

        public interface FileColumns extends MediaColumns {
            String PARENT = "parent";
            String MEDIA_TYPE = "media_type";
            int MEDIA_TYPE_NONE = 0;
            int MEDIA_TYPE_IMAGE = 1;
            int MEDIA_TYPE_AUDIO = 2;
            int MEDIA_TYPE_VIDEO = 3;
            int MEDIA_TYPE_PLAYLIST = 4;
        }
    }

    public static final class Video {
        private Video() {
        }

        public interface VideoColumns extends MediaColumns {
            String ARTIST = "artist";
            String ALBUM = "album";
            String RESOLUTION = "resolution";
            String DESCRIPTION = "description";
        }

        public static final class Media implements VideoColumns {
            private Media() {
            }

            public static final Uri INTERNAL_CONTENT_URI =
                    Uri.parse("content://media/internal/video/media");
            public static final Uri EXTERNAL_CONTENT_URI =
                    Uri.parse("content://media/external/video/media");

            public static Uri getContentUri(String volumeName) {
                return Uri.parse("content://media/" + volumeName + "/video/media");
            }
        }
    }

    public static final class Audio {
        private Audio() {
        }

        public interface AudioColumns extends MediaColumns {
            String TITLE_KEY = "title_key";
            String BOOKMARK = "bookmark";
            String ARTIST_ID = "artist_id";
            String ARTIST = "artist";
            String ARTIST_KEY = "artist_key";
            String COMPOSER = "composer";
            String ALBUM_ID = "album_id";
            String ALBUM = "album";
            String ALBUM_KEY = "album_key";
            String TRACK = "track";
            String YEAR = "year";
            String IS_MUSIC = "is_music";
            String IS_PODCAST = "is_podcast";
            String IS_RINGTONE = "is_ringtone";
            String IS_ALARM = "is_alarm";
            String IS_NOTIFICATION = "is_notification";
        }

        public static final class Media implements AudioColumns {
            private Media() {
            }

            public static final Uri INTERNAL_CONTENT_URI =
                    Uri.parse("content://media/internal/audio/media");
            public static final Uri EXTERNAL_CONTENT_URI =
                    Uri.parse("content://media/external/audio/media");
            public static final String CONTENT_TYPE = "vnd.android.cursor.dir/audio";
            public static final String DEFAULT_SORT_ORDER = "title_key";
            public static final String RECORD_SOUND_ACTION = "android.provider.MediaStore.RECORD_SOUND";

            public static Uri getContentUri(String volumeName) {
                return Uri.parse("content://media/" + volumeName + "/audio/media");
            }
        }

        public interface AlbumColumns {
            String ALBUM_ID = "album_id";
            String ALBUM = "album";
            String ARTIST = "artist";
            String NUMBER_OF_SONGS = "numsongs";
            String NUMBER_OF_SONGS_FOR_ARTIST = "numsongs_by_artist";
            String FIRST_YEAR = "minyear";
            String LAST_YEAR = "maxyear";
            String ALBUM_KEY = "album_key";
            String ALBUM_ART = "album_art";
        }

        public static final class Albums implements AlbumColumns {
            private Albums() {
            }

            public static final String _ID = "_id";
            public static final Uri INTERNAL_CONTENT_URI =
                    Uri.parse("content://media/internal/audio/albums");
            public static final Uri EXTERNAL_CONTENT_URI =
                    Uri.parse("content://media/external/audio/albums");
            public static final String DEFAULT_SORT_ORDER = "album_key";

            public static Uri getContentUri(String volumeName) {
                return Uri.parse("content://media/" + volumeName + "/audio/albums");
            }
        }

        public interface ArtistColumns {
            String ARTIST = "artist";
            String ARTIST_KEY = "artist_key";
            String NUMBER_OF_ALBUMS = "number_of_albums";
            String NUMBER_OF_TRACKS = "number_of_tracks";
        }

        public static final class Artists implements ArtistColumns {
            private Artists() {
            }

            public static final String _ID = "_id";
            public static final Uri INTERNAL_CONTENT_URI =
                    Uri.parse("content://media/internal/audio/artists");
            public static final Uri EXTERNAL_CONTENT_URI =
                    Uri.parse("content://media/external/audio/artists");
            public static final String DEFAULT_SORT_ORDER = "artist_key";
        }

        public interface PlaylistsColumns {
            String NAME = "name";
            String DATA = "_data";
            String DATE_ADDED = "date_added";
            String DATE_MODIFIED = "date_modified";
        }

        public static final class Playlists implements PlaylistsColumns {
            private Playlists() {
            }

            public static final String _ID = "_id";
            public static final Uri INTERNAL_CONTENT_URI =
                    Uri.parse("content://media/internal/audio/playlists");
            public static final Uri EXTERNAL_CONTENT_URI =
                    Uri.parse("content://media/external/audio/playlists");
        }

        public interface GenresColumns {
            String NAME = "name";
        }

        public static final class Genres implements GenresColumns {
            private Genres() {
            }

            public static final String _ID = "_id";
            public static final Uri INTERNAL_CONTENT_URI =
                    Uri.parse("content://media/internal/audio/genres");
            public static final Uri EXTERNAL_CONTENT_URI =
                    Uri.parse("content://media/external/audio/genres");
        }
    }

    public static final class Images {
        private Images() {
        }

        public interface ImageColumns extends MediaColumns {
            String DESCRIPTION = "description";
            String LATITUDE = "latitude";
            String LONGITUDE = "longitude";
        }

        public static final class Media implements ImageColumns {
            private Media() {
            }

            /** 그 주소의 사진. 메아리에는 사진첩이 없어서 앱 자신의 자료 창구나 파일만 열린다. */
            public static android.graphics.Bitmap getBitmap(
                    android.content.ContentResolver resolver, Uri uri)
                    throws java.io.FileNotFoundException, java.io.IOException {
                java.io.InputStream in = resolver.openInputStream(uri);
                try {
                    return android.graphics.BitmapFactory.decodeStream(in);
                } finally {
                    if (in != null) {
                        in.close();
                    }
                }
            }

            public static final Uri INTERNAL_CONTENT_URI =
                    Uri.parse("content://media/internal/images/media");
            public static final Uri EXTERNAL_CONTENT_URI =
                    Uri.parse("content://media/external/images/media");
        }
    }
}
