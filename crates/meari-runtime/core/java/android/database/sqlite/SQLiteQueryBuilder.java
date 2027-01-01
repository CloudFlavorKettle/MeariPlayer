/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

import android.database.Cursor;

/** 찾는 명령(SELECT)을 조각들로 짜 맞추는 것. */
public class SQLiteQueryBuilder {
    private String tables = "";
    private StringBuilder where;
    private boolean distinct;

    public void setDistinct(boolean distinct) {
        this.distinct = distinct;
    }

    public String getTables() {
        return tables;
    }

    public void setTables(String inTables) {
        tables = inTables;
    }

    public void appendWhere(CharSequence inWhere) {
        if (where == null) {
            where = new StringBuilder(inWhere.length() + 16);
        }
        where.append(inWhere);
    }

    public void appendWhereEscapeString(String inWhere) {
        if (where == null) {
            where = new StringBuilder(inWhere.length() + 16);
        }
        android.database.DatabaseUtils.appendEscapedSQLString(where, inWhere);
    }

    public static String buildQueryString(boolean distinct, String tables, String[] columns,
            String where, String groupBy, String having, String orderBy, String limit) {
        if ((groupBy == null || groupBy.length() == 0) && having != null && having.length() > 0) {
            throw new IllegalArgumentException(
                    "HAVING clauses are only permitted when using a groupBy clause");
        }
        StringBuilder query = new StringBuilder(120);
        query.append("SELECT ");
        if (distinct) {
            query.append("DISTINCT ");
        }
        if (columns != null && columns.length != 0) {
            appendColumns(query, columns);
        } else {
            query.append("* ");
        }
        query.append("FROM ");
        query.append(tables);
        appendClause(query, " WHERE ", where);
        appendClause(query, " GROUP BY ", groupBy);
        appendClause(query, " HAVING ", having);
        appendClause(query, " ORDER BY ", orderBy);
        appendClause(query, " LIMIT ", limit);
        return query.toString();
    }

    private static void appendClause(StringBuilder s, String name, String clause) {
        if (clause != null && clause.length() > 0) {
            s.append(name);
            s.append(clause);
        }
    }

    public static void appendColumns(StringBuilder s, String[] columns) {
        for (int i = 0; i < columns.length; i++) {
            String column = columns[i];
            if (column != null) {
                if (i > 0) {
                    s.append(", ");
                }
                s.append(column);
            }
        }
        s.append(' ');
    }

    public String buildQuery(String[] projectionIn, String selection, String groupBy,
            String having, String sortOrder, String limit) {
        boolean hasBase = where != null && where.length() > 0;
        boolean hasMore = selection != null && selection.length() > 0;
        StringBuilder all = new StringBuilder();
        if (hasBase) {
            all.append(where.toString());
            if (hasMore) {
                all.append(" AND ");
            }
        }
        if (hasMore) {
            all.append('(').append(selection).append(')');
        }
        return buildQueryString(distinct, tables, projectionIn, all.toString(), groupBy, having,
                sortOrder, limit);
    }

    public Cursor query(SQLiteDatabase db, String[] projectionIn, String selection,
            String[] selectionArgs, String groupBy, String having, String sortOrder) {
        return query(db, projectionIn, selection, selectionArgs, groupBy, having, sortOrder,
                null);
    }

    public Cursor query(SQLiteDatabase db, String[] projectionIn, String selection,
            String[] selectionArgs, String groupBy, String having, String sortOrder,
            String limit) {
        if (tables == null) {
            return null;
        }
        return db.rawQuery(
                buildQuery(projectionIn, selection, groupBy, having, sortOrder, limit),
                selectionArgs);
    }
}
