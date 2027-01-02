/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

/**
 * 목록을 글로 거르는 것. 폰에서는 거르는 일을 다른 스레드에서 하지만, 메아리에서는 메인 스레드의
 * 다음 차례에 거르고 바로 결과를 알린다.
 */
public abstract class Filter {
    protected static class FilterResults {
        public Object values;
        public int count;

        public FilterResults() {
        }
    }

    public interface FilterListener {
        void onFilterComplete(int count);
    }

    public Filter() {
    }

    public final void filter(CharSequence constraint) {
        filter(constraint, null);
    }

    public final void filter(final CharSequence constraint, final FilterListener listener) {
        dev.meari.android.Host.mainHandler().post(new Runnable() {
            @Override
            public void run() {
                FilterResults results = performFiltering(constraint);
                if (results == null) {
                    results = new FilterResults();
                }
                publishResults(constraint, results);
                if (listener != null) {
                    listener.onFilterComplete(results.count);
                }
            }
        });
    }

    protected abstract FilterResults performFiltering(CharSequence constraint);

    protected abstract void publishResults(CharSequence constraint, FilterResults results);

    public CharSequence convertResultToString(Object resultValue) {
        return resultValue == null ? "" : resultValue.toString();
    }
}
