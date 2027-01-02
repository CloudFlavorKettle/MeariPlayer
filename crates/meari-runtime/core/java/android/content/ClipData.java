/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

/** 클립보드에 담는 것. 메아리는 글자 하나만 담는다. */
public class ClipData implements android.os.Parcelable {
    public static class Item {
        private final CharSequence text;

        public Item(CharSequence text) {
            this.text = text;
        }

        public CharSequence getText() {
            return text;
        }

        public CharSequence coerceToText(Context context) {
            return text == null ? "" : text;
        }

        public android.net.Uri getUri() {
            return null;
        }

        public Intent getIntent() {
            return null;
        }
    }

    private final CharSequence label;
    private final Item item;

    public ClipData(CharSequence label, String[] mimeTypes, Item item) {
        this.label = label;
        this.item = item;
    }

    public static ClipData newPlainText(CharSequence label, CharSequence text) {
        return new ClipData(label, new String[] {"text/plain"}, new Item(text));
    }

    public int getItemCount() {
        return 1;
    }

    public Item getItemAt(int index) {
        return item;
    }

    public CharSequence getLabel() {
        return label;
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(android.os.Parcel dest, int flags) {
        dest.writeValue(this);
    }
}
