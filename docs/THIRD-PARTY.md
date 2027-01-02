# 외부 코드·도구 기록

외부 코드를 가져오거나 의존성을 추가할 때, 먼저 라이선스를 확인하고 여기에 적는다.

## 가져온 소스 코드

없음.

바이너리 XML 파서(`crates/meari-apk/src/axml.rs`)는 AOSP `ResourceTypes.h`에 공개된
파일 형식을 참고해 직접 작성했으며, AOSP 코드를 복사하지 않았다.
DEX 파서(`crates/meari-dex`)도 AOSP 문서 "Dalvik Executable format"에 공개된 형식을
참고해 직접 작성했다. 명령어 표(`insn/table.rs`)는 AOSP 문서 "Dalvik bytecode"에 공개된
명령어 이름과 형식을 옮긴 것이다.
해석기(`crates/meari-runtime/src/exec`)는 같은 문서에 적힌 명령어의 동작과 자바 언어
명세의 계산 규칙을 보고 직접 작성했다. 자바 기본 클래스(`java.rs`)도 공개된 API의
동작을 직접 구현한 것으로, AOSP나 OpenJDK의 코드를 가져오지 않았다.

## Rust 의존성 (실행 파일에 포함됨)

| 크레이트 | 용도 | 라이선스 |
|---|---|---|
| zip | APK(zip) 읽기 | MIT |
| flate2, miniz_oxide, crc32fast 등 zip의 하위 의존성 | deflate 해제, CRC | MIT 또는 Apache-2.0 계열 |
| png와 그 하위 의존성(fdeflate, simd-adler32 등) | 앱의 그림(PNG) 읽기 | MIT 또는 Apache-2.0 (simd-adler32는 MIT) |
| num-bigint, num-integer, num-traits (와 빌드 때만 쓰는 autocfg) | 큰 수 계산 (`BigInteger`·`BigDecimal`의 밑) | MIT 또는 Apache-2.0 |
| fancy-regex와 그 하위 의존성(regex-automata, regex-syntax, bit-set, bit-vec 등) | 정규식 | fancy-regex: MIT. 나머지: MIT 또는 Apache-2.0 |
| lewton과 그 하위 의존성(ogg, byteorder, tinyvec) | 앱의 소리 파일(Ogg Vorbis) 풀기 | lewton: MIT 또는 Apache-2.0. ogg: BSD-3-Clause. byteorder: Unlicense 또는 MIT. tinyvec: Zlib, Apache-2.0 또는 MIT |
| rusqlite, libsqlite3-sys와 그 하위 의존성(hashlink, hashbrown, foldhash, fallible-iterator, fallible-streaming-iterator, smallvec, bitflags 등. 빌드 때만 쓰는 cc 등) | 데이터베이스 (`SQLiteDatabase`의 밑). libsqlite3-sys에 담긴 SQLite 3.55.0의 C 소스를 함께 빌드해 실행 파일에 넣는다 | rusqlite·libsqlite3-sys: MIT. SQLite 자체: 저작권 없음(public domain). foldhash: Zlib. 나머지: MIT 또는 Apache-2.0 |
| chrono와 그 하위 의존성(num-traits, iana-time-zone, 윈도우에서는 windows-link) | 이 컴퓨터의 시간대가 어느 시각에 UTC와 얼마나 차이 나는지 묻기 (`TimeZone`의 밑) | MIT 또는 Apache-2.0 |
| getrandom과 그 하위 의존성(cfg-if, 윈도우 밖에서는 libc) | 운영체제가 주는 난수 얻기 (`SecureRandom`의 밑) | MIT 또는 Apache-2.0 |
| unicode-general-category | 글자가 유니코드의 어느 갈래인지 알기 (`Character.getType`의 밑) | Apache-2.0 |
| unicode-bidi | 글자가 쓰이는 방향의 갈래 알기 (`Character.getDirectionality`의 밑) | MIT 또는 Apache-2.0 |
| windows-sys (윈도우에서만) | Win32 API 호출 | MIT 또는 Apache-2.0 |

정확한 목록과 버전은 `Cargo.lock`과 `cargo tree`로 확인한다.

## 테스트 앱 빌드 도구 (저장소·실행 파일에 포함되지 않음)

`tests/fixtures`의 hello.apk, interp.dex, interp-debug.dex를 만들 때만 쓴다. 이 파일들에는
우리 자바 코드(와 D8이 그 코드에서 만들어 낸 람다용 클래스), 매니페스트만 들어 있다.
interp.expected.txt는 같은 자바 코드를 OpenJDK에서 실행해 얻은 출력이다.

| 도구 | 용도 | 라이선스 |
|---|---|---|
| aapt (우분투 `aapt` 패키지) | 매니페스트를 바이너리 XML로 변환, APK 포장 | Apache-2.0 |
| android.jar API 23 (우분투 `libandroid-23-java`) | 컴파일할 때 참조만 함 | Apache-2.0 |
| R8/D8 8.7.18 | 자바 클래스를 DEX로 변환 | BSD 3-Clause |

## AOSP 자바 기본 부품

자바 기본 부품(`java.lang`, `java.util` 등)은 AOSP에서 가져온다. 가져오기 전에 전체
라이선스를 조사했고(아래 "라이선스 조사"), 실제로 가져온 파일은 "가져온 파일"에 적는다.

- 출처: `https://android.googlesource.com/platform/libcore`
- 버전: 태그 `android-6.0.1_r81` (커밋 `5bfcb2534dcdb777849221e4ff3e7f73484bd508`)
- 방법: `luni`, `libart`, `dalvik`, `xml`, `json`의 `src/main/java` 아래 자바 파일 1,461개의
  머리말을 스크립트로 분류하고, 분류가 애매한 파일은 직접 열어 확인했다.
  머리말만 본 것이므로, 파일을 가져올 때 그 파일을 다시 확인한다.

| 머리말의 라이선스 | 파일 수 | 해당하는 곳 |
|---|---|---|
| Apache-2.0 (Apache Harmony에서 온 것) | 1,065 | `java.lang`, `java.util`, `java.io` 등 대부분 |
| Apache-2.0 (안드로이드가 쓴 것) | 219 | `libcore.*`, `dalvik.*`, 일부 `java.*` |
| 퍼블릭 도메인 (CC0) | 121 | `java.util.concurrent` 전체, `java.util`의 `ArrayDeque`·`Deque`·`Queue`·`AbstractQueue`·`NavigableMap`·`NavigableSet` |
| W3C 소프트웨어 라이선스 | 39 | `org.w3c.dom` 등 XML 인터페이스 |
| ICU 라이선스 (IBM) | 9 | `java.util.Grego`, `java.nio.charset`의 ICU 변환기, `libcore.icu` 일부 |
| MIT 계열 (kXML) | 2 | `org.kxml2.io` |
| 머리말 없음 | 6 | `org.xmlpull.v1` 5개, `java.util.prefs.NodeSet` |

(Apache와 퍼블릭 도메인 표시가 함께 있는 파일 2개는 Apache 쪽에 넣어 셌다.)

### 라이선스 조사

확인된 것:
- GPL인 파일은 없다. (안드로이드 7.0부터 들어온 OpenJDK 코드가 이 버전에는 없다.)
- 처음 가져올 범위인 `java.lang`, `java.util`(concurrent 포함)은 Apache-2.0과 퍼블릭
  도메인뿐이고, 예외는 둘이다.
  - `java/util/Grego.java`: ICU 라이선스. 달력 계산에만 쓰인다. 가져오지 않거나,
    가져온다면 ICU 라이선스 고지를 함께 둔다.
  - `java/lang/StrictMath.java`: Apache-2.0 머리말 아래에 fdlibm(Sun Microsystems)의
    고지가 있다. "이 고지를 보존하면 자유롭게 사용·복사·수정·배포"할 수 있는 조건이다.

가져올 때 지킬 것:
- Apache-2.0 제4조: 라이선스 사본을 함께 두고, 각 파일의 저작권·라이선스 머리말을
  그대로 두며, 고친 파일에는 고쳤다는 표시를 하고, libcore의 `NOTICE` 파일 중 해당하는
  부분(안드로이드, Apache Harmony, 그리고 포함했다면 ICU·fdlibm 등)을 배포물에 넣는다.
- 퍼블릭 도메인 파일은 조건이 없지만 머리말은 그대로 둔다.
- 머리말이 없는 파일과 XML 관련(W3C, kXML, xmlpull)은 처음에는 범위가 아니었다. 그 뒤
  kXML의 파서 하나를 가져왔다 (아래 "MIT (kXML)"). 머리말이 없는 xmlpull 파일과 W3C 파일은
  여전히 가져오지 않는다.

### 가져온 파일

- 위치: `third_party/aosp-libcore/src/` (자바 소스 301개). 모두 **고치지 않은 원본 그대로**다.
  고치는 파일이 생기면 파일 머리말에 고쳤다는 표시를 하고 여기에 적는다.
- 변환한 결과: `crates/meari-runtime/core/core.dex`. `third_party/aosp-libcore/build.sh`가
  위 소스와 메아리가 직접 쓴 자바 소스(아래)를 javac과 D8으로 변환해 만들며, 런타임
  실행 파일 안에 들어간다.
- 함께 둔 고지: `third_party/aosp-libcore/NOTICE`(libcore의 NOTICE 전체),
  `third_party/aosp-libcore/LICENSE`(Apache-2.0). 윈도우용 배포 묶음에도 넣는다.
- 파일마다 머리말을 확인해 분류했다.

**Apache-2.0 (Apache Harmony에서 온 것): 204개**

`java/io/InterruptedIOException`, `java/lang/EnumConstantNotPresentException`, `java/lang/TypeNotPresentException`, `java/lang/annotation/AnnotationFormatError`, `java/lang/annotation/AnnotationTypeMismatchException`, `java/lang/annotation/IncompleteAnnotationException`, `java/lang/reflect/AnnotatedElement`, `java/lang/reflect/GenericArrayType`, `java/lang/reflect/GenericDeclaration`, `java/lang/reflect/InvocationHandler`, `java/lang/reflect/MalformedParameterizedTypeException`, `java/lang/reflect/Member`, `java/lang/reflect/ParameterizedType`, `java/lang/reflect/UndeclaredThrowableException`, `java/lang/reflect/WildcardType`, `java/net/Authenticator`, `java/net/BindException`, `java/net/CacheRequest`, `java/net/CacheResponse`, `java/net/ConnectException`, `java/net/CookieHandler`, `java/net/CookieManager`, `java/net/CookiePolicy`, `java/net/CookieStore`, `java/net/CookieStoreImpl`, `java/net/HttpCookie`, `java/net/HttpRetryException`, `java/net/InetSocketAddress`, `java/net/NoRouteToHostException`, `java/net/PasswordAuthentication`, `java/net/PortUnreachableException`, `java/net/Proxy`, `java/net/ProxySelector`, `java/net/ProxySelectorImpl`, `java/net/ResponseCache`, `java/net/SocketAddress`, `java/net/SocketException`, `java/net/SocketTimeoutException`, `java/net/URI`, `java/net/URISyntaxException`, `java/net/URLDecoder`, `java/net/URLEncoder`, `java/nio/charset/CharacterCodingException`, `java/nio/charset/MalformedInputException`, `java/nio/charset/UnmappableCharacterException`, `java/sql/Date`, `java/sql/Time`, `java/sql/Timestamp`, `java/util/Observable`, `java/util/Observer`, `libcore/net/UriCodec`, `java/util/EnumSet`, `java/util/HugeEnumSet`, `java/util/MiniEnumSet`, `java/util/IdentityHashMap`, `java/lang/RuntimePermission`, `java/lang/reflect/Modifier`, `java/security/BasicPermission`, `java/security/Guard`, `java/security/Permission`, `java/security/PermissionCollection`, `java/util/WeakHashMap`, `java/lang/InstantiationException`, `java/lang/SecurityException`, `java/lang/annotation/Annotation`, `java/lang/annotation/Documented`, `java/lang/annotation/ElementType`, `java/lang/annotation/Inherited`, `java/lang/annotation/Retention`, `java/lang/annotation/RetentionPolicy`, `java/lang/annotation/Target`, `java/util/BitSet`, `java/text/AttributedCharacterIterator`, `java/text/CharacterIterator`, `java/text/DateFormat`, `java/text/DateFormatSymbols`, `java/text/DecimalFormatSymbols`, `java/text/FieldPosition`, `java/text/Format`, `java/text/NumberFormat`, `java/text/ParseException`, `java/text/ParsePosition`, `java/text/SimpleDateFormat`, `java/util/Calendar`, `java/util/Date`, `java/util/EnumMap`, `java/util/GregorianCalendar`, `java/util/SimpleTimeZone`, `java/io/InvalidClassException`, `java/io/NotActiveException`, `java/io/NotSerializableException`, `java/io/ObjectInput`, `java/io/ObjectOutput`, `java/io/StreamCorruptedException`, `java/math/BigDecimal`, `java/math/BigInteger`, `java/math/BitLevel`, `java/math/Conversion`, `java/math/Division`, `java/math/Logical`, `java/math/MathContext`, `java/math/Multiplication`, `java/math/Primality`, `java/math/RoundingMode`, `java/io/BufferedInputStream`, `java/io/BufferedOutputStream`, `java/io/BufferedReader`, `java/io/BufferedWriter`, `java/io/ByteArrayInputStream`, `java/io/ByteArrayOutputStream`, `java/io/CharArrayReader`, `java/io/CharArrayWriter`, `java/io/Closeable`, `java/io/DataInput`, `java/io/DataInputStream`, `java/io/DataOutput`, `java/io/DataOutputStream`, `java/io/EOFException`, `java/io/File`, `java/io/FileFilter`, `java/io/FileNotFoundException`, `java/io/FileReader`, `java/io/FileWriter`, `java/io/FilenameFilter`, `java/io/FilterInputStream`, `java/io/FilterOutputStream`, `java/io/Flushable`, `java/io/IOException`, `java/io/InputStream`, `java/io/InvalidObjectException`, `java/io/ObjectStreamException`, `java/io/OutputStream`, `java/io/PrintStream`, `java/io/PrintWriter`, `java/io/PushbackInputStream`, `java/io/Reader`, `java/io/Serializable`, `java/io/StringReader`, `java/io/StringWriter`, `java/io/SyncFailedException`, `java/io/UTFDataFormatException`, `java/io/UnsupportedEncodingException`, `java/io/Writer`, `java/lang/Appendable`, `java/lang/Boolean`, `java/lang/Byte`, `java/lang/Character`, `java/lang/Cloneable`, `java/lang/Comparable`, `java/lang/Double`, `java/lang/Float`, `java/lang/Integer`, `java/lang/Iterable`, `java/lang/Long`, `java/lang/Math`, `java/lang/Number`, `java/lang/Readable`, `java/lang/Runnable`, `java/lang/Short`, `java/lang/StackTraceElement`, `java/lang/reflect/Type`, `java/lang/reflect/TypeVariable`, `java/nio/ByteOrder`, `java/nio/charset/ModifiedUtf8`, `java/util/AbstractCollection`, `java/util/AbstractList`, `java/util/AbstractMap`, `java/util/AbstractSequentialList`, `java/util/AbstractSet`, `java/util/ArrayList`, `java/util/Arrays`, `java/util/Collection`, `java/util/Collections`, `java/util/Comparator`, `java/util/ConcurrentModificationException`, `java/util/Dictionary`, `java/util/DualPivotQuicksort`, `java/util/EmptyStackException`, `java/util/Enumeration`, `java/util/HashMap`, `java/util/HashSet`, `java/util/Hashtable`, `java/util/IllegalFormatConversionException`, `java/util/IllegalFormatException`, `java/util/Iterator`, `java/util/LinkedHashMap`, `java/util/LinkedHashSet`, `java/util/LinkedList`, `java/util/List`, `java/util/ListIterator`, `java/util/Map`, `java/util/MapEntry`, `java/util/MissingFormatArgumentException`, `java/util/NoSuchElementException`, `java/util/Random`, `java/util/RandomAccess`, `java/util/Set`, `java/util/SortedMap`, `java/util/SortedSet`, `java/util/Stack`, `java/util/Timer`, `java/util/TimerTask`, `java/util/TreeSet`, `java/util/UnknownFormatConversionException`, `java/util/Vector`, `libcore/io/Memory`, `libcore/util/SneakyThrow`

**Apache-2.0 (AOSP): 22개**

`libcore/net/http/HttpDate`, `libcore/net/url/UrlUtils`, `libcore/internal/StringPool` (아래 KXmlParser가 쓴다), `java/util/concurrent/CopyOnWriteArrayList`, `org/json/JSON`, `org/json/JSONArray`, `org/json/JSONException`, `org/json/JSONObject`, `org/json/JSONStringer`, `org/json/JSONTokener` (libcore의 `json` 모듈), `libcore/math/MathUtils`, `java/lang/AutoCloseable`, `java/lang/IntegralToString`, `java/util/ComparableTimSort`, `java/util/Objects`, `java/util/TimSort`, `java/util/TreeMap`, `java/util/regex/Splitter`, `libcore/io/SizeOf`, `libcore/io/Streams`, `libcore/util/EmptyArray`, `libcore/util/Objects`

**퍼블릭 도메인 (CC0, Doug Lea 등): 71개**

`java.util.concurrent`의 65개 (JSR-166. 머리말에 "released to the public domain"이라고 적혀 있다):
`java/util/concurrent/AbstractExecutorService`, `java/util/concurrent/ArrayBlockingQueue`, `java/util/concurrent/BlockingDeque`, `java/util/concurrent/BlockingQueue`, `java/util/concurrent/BrokenBarrierException`, `java/util/concurrent/Callable`, `java/util/concurrent/CancellationException`, `java/util/concurrent/CompletionService`, `java/util/concurrent/ConcurrentHashMap`, `java/util/concurrent/ConcurrentLinkedDeque`, `java/util/concurrent/ConcurrentLinkedQueue`, `java/util/concurrent/ConcurrentMap`, `java/util/concurrent/ConcurrentNavigableMap`, `java/util/concurrent/ConcurrentSkipListMap`, `java/util/concurrent/ConcurrentSkipListSet`, `java/util/concurrent/CopyOnWriteArraySet`, `java/util/concurrent/CountDownLatch`, `java/util/concurrent/CyclicBarrier`, `java/util/concurrent/DelayQueue`, `java/util/concurrent/Delayed`, `java/util/concurrent/ExecutionException`, `java/util/concurrent/Executor`, `java/util/concurrent/ExecutorCompletionService`, `java/util/concurrent/ExecutorService`, `java/util/concurrent/Executors`, `java/util/concurrent/Future`, `java/util/concurrent/FutureTask`, `java/util/concurrent/LinkedBlockingDeque`, `java/util/concurrent/LinkedBlockingQueue`, `java/util/concurrent/PriorityBlockingQueue`, `java/util/concurrent/RejectedExecutionException`, `java/util/concurrent/RejectedExecutionHandler`, `java/util/concurrent/RunnableFuture`, `java/util/concurrent/RunnableScheduledFuture`, `java/util/concurrent/ScheduledExecutorService`, `java/util/concurrent/ScheduledFuture`, `java/util/concurrent/ScheduledThreadPoolExecutor`, `java/util/concurrent/Semaphore`, `java/util/concurrent/SynchronousQueue`, `java/util/concurrent/ThreadFactory`, `java/util/concurrent/ThreadLocalRandom`, `java/util/concurrent/ThreadPoolExecutor`, `java/util/concurrent/TimeUnit`, `java/util/concurrent/TimeoutException`, `java/util/concurrent/atomic/AtomicBoolean`, `java/util/concurrent/atomic/AtomicInteger`, `java/util/concurrent/atomic/AtomicIntegerArray`, `java/util/concurrent/atomic/AtomicIntegerFieldUpdater`, `java/util/concurrent/atomic/AtomicLong`, `java/util/concurrent/atomic/AtomicLongArray`, `java/util/concurrent/atomic/AtomicLongFieldUpdater`, `java/util/concurrent/atomic/AtomicMarkableReference`, `java/util/concurrent/atomic/AtomicReference`, `java/util/concurrent/atomic/AtomicReferenceArray`, `java/util/concurrent/atomic/AtomicReferenceFieldUpdater`, `java/util/concurrent/atomic/AtomicStampedReference`, `java/util/concurrent/locks/AbstractOwnableSynchronizer`, `java/util/concurrent/locks/AbstractQueuedLongSynchronizer`, `java/util/concurrent/locks/AbstractQueuedSynchronizer`, `java/util/concurrent/locks/Condition`, `java/util/concurrent/locks/Lock`, `java/util/concurrent/locks/LockSupport`, `java/util/concurrent/locks/ReadWriteLock`, `java/util/concurrent/locks/ReentrantLock`, `java/util/concurrent/locks/ReentrantReadWriteLock`

그 밖: `java/util/AbstractQueue`, `java/util/ArrayDeque`, `java/util/Deque`, `java/util/NavigableMap`, `java/util/NavigableSet`, `java/util/Queue`

**MIT (kXML): 1개**

`org/kxml2/io/KXmlParser` (XML 글을 읽는 부품. `android.util.Xml.newPullParser()`가 이것을 준다).
머리말: "Copyright (c) 2002,2003, Stefan Haustein, Oberhausen, Rhld., Germany"와 MIT 라이선스
전문. 조건은 저작권 표시와 허가 글을 사본에 남기는 것 하나다: 파일의 머리말을 그대로 두었고,
같은 글이 `third_party/aosp-libcore/NOTICE`의 "NOTICE file for the KXML License" 부분에 있어
배포 묶음에도 들어간다. MIT는 Apache-2.0과 함께 쓸 수 있다 (메아리 자체의 라이선스는 그대로
Apache-2.0이고, 이 파일 하나만 MIT 조건을 따른다).

이 부품이 구현하는 인터페이스 `org.xmlpull.v1.XmlPullParser`와 `XmlPullParserException`은
AOSP의 파일에 라이선스 머리말이 없어서 가져오지 않고, 공개된 API 설명의 이름과 메서드 모양에
맞춰 직접 썼다 (`crates/meari-runtime/core/java/org/xmlpull/v1/`).

### 가져오지 않고 직접 만든 것

AOSP의 해당 코드가 기계어 라이브러리(ICU 등)나 런타임 안쪽에 기대어 그대로 쓸 수 없는
것들이다. AOSP 코드를 옮기지 않고 공개된 API 설명에 맞춰 새로 썼다 (Apache-2.0, 메아리).

- Rust로 (`crates/meari-runtime/src/`): `Object`, `Class`, `String`, `StringBuilder`,
  `StringBuffer`, `Throwable`과 기본 예외들, `Enum`, `System`, `ThreadLocal`, `java.lang.reflect.Method`(메서드 찾아 부르기만),
  `StrictMath`(fdlibm 고지가 있는 원본을 피하려고 `sqrt`, `log`만 둠),
  `java.io.ObjectStreamField`(빈 껍데기), 실수와 글자 사이의 변환(`RealToString`,
  `StringToReal` 대신), 서식 문자열 해석(`java.util.Formatter` 대신),
  `Math`·`Character`·`Float`·`Double`의 네이티브 메서드.
- 자바로 (`crates/meari-runtime/core/java/`): `java.io.InputStreamReader`,
  `java.io.OutputStreamWriter`, `java.io.FileInputStream`, `java.io.FileOutputStream`,
  `java.io.FileDescriptor`, `java.io.ObjectOutputStream`·`java.io.ObjectInputStream`(저장되는
  모양은 메아리만의 것이다. 밑은 Rust의 `serial.rs`), `java.math.BigInt`(AOSP 것은 OpenSSL에
  기대어 쓸 수 없다. 셈은 Rust의 `bigint.rs`가 한다), `java.util.regex`의 `Pattern`·`Matcher`·
  `MatchResult`·`PatternSyntaxException`(AOSP 것은 ICU에 기대어 쓸 수 없다. 찾는 일은 Rust의
  `regex.rs`가 한다), `java.util.Locale`(AOSP 것은 ICU에 기대어 쓸 수 없다. 이름만 담는다), `java.lang.Void`,
  `java.util.TimeZone`(AOSP 것은 시간대 자료 파일에 기대어 쓸 수 없다. 이 컴퓨터의 시간대는
  Rust 쪽이 운영체제에 묻는다), `java.util.Currency`, `java.text.DecimalFormat`, 그리고
  `libcore.icu`의 `LocaleData`·`ICU`·`TimeZoneNames`(AOSP 것은 모두 ICU에 기대어 쓸 수 없다.
  가져온 날짜·숫자 서식 클래스가 찾는 이름과 모양만 맞췄고, 달·요일 이름과 날짜 모양 같은
  내용은 영어와 한국어의 흔한 표기를 직접 적었다),
  `java.util.UUID`(AOSP 것은 보안용 난수와 MD5에 기대어 쓸 수 없다), `java.util.Base64`(안드로이드
  6.0 뒤에 생긴 것이라 원본이 GPL 계열이다),
  `java.nio`의 `Buffer`·`ByteBuffer`와 그 예외 셋(AOSP 것은 운영체제의 메모리를 직접 만지는
  부품에 기대어 쓸 수 없다. 자바 배열 위에 놓인 것만 새로 썼다), `java.util.function`의
  인터페이스 24개(안드로이드 6.0 뒤에 생긴 것이라 원본이 GPL 계열이다. 공개된 API 설명의
  이름과 메서드 모양만 맞췄고 덧붙은 메서드는 없다),
  `sun.misc.Unsafe`(AOSP 것은 런타임 안쪽(ART)에 기대어 쓸 수 없다. 가져온
  `java.util.concurrent`가 쓰는 메서드만, 메아리의 자리 번호로 새로 썼다. 밑은 Rust의
  `lowlevel.rs`), `java.lang.ref`의 `Reference`·`WeakReference`·`SoftReference`·
  `PhantomReference`·`ReferenceQueue`(AOSP 것은 ART의 쓰레기 수집에 맞물려 있어 쓸 수 없다),
  `java.lang.Runtime`·`java.lang.ClassLoader`·`dalvik.system.VMStack`(같은 까닭. 공개된 API의
  모양만 맞췄다),
  `java.lang.reflect.Field`·`java.lang.NoSuchFieldException`(AOSP의 `Field`는 런타임 안쪽(ART)에
  기대어 쓸 수 없다. 값을 읽고 쓰는 일은 Rust의 `reflect.rs`가 한다),
  `java.nio.charset`의 `Charset`·`StandardCharsets`·`UnsupportedCharsetException`(AOSP 것은
  ICU의 변환기에 기대어 쓸 수 없다. 이름만 담고, 글자를 바꾸는 일은 Rust의 `strings.rs`가 한다),
  `dev.meari.runtime.HostFiles`(파일 읽고 쓰기의 밑바닥), `java.lang.Thread`(AOSP 것은
  런타임 안쪽(VMThread)에 기대어 쓸 수 없다. 스레드를 실제로 돌리는 일은 Rust 쪽
  `threads.rs`가 한다).
- 인터넷과 보안 쪽의 껍데기도 직접 썼다 (메아리는 인터넷에 나가지 않는다. AOSP 것은 운영체제의
  소켓과 OpenSSL·BouncyCastle에 기대어 쓸 수 없다): `java.net`의 `InetAddress`·`Inet4Address`·
  `Inet6Address`·`Socket`·`ServerSocket`·`IDN`, `javax.net.SocketFactory`, `javax.net.ssl`의
  `SSLContext`·`SSLSocketFactory`·`SSLSocket`·`SSLSession`·`SSLParameters`·`TrustManager`·
  `X509TrustManager`·`TrustManagerFactory`·`KeyManager`·`HostnameVerifier`·`HttpsURLConnection`과
  예외 넷, `java.security`의 `Security`·`Provider`·`KeyStore`·`Principal`과 예외 열,
  `java.security.cert`의 `Certificate`·`X509Certificate`·`CertificateFactory`·`CertificateException`,
  `javax.security.auth.x500.X500Principal`, `java.nio.channels.spi.SelectorProvider`,
  `java.nio.MappedByteBuffer`. 그리고 `java.util.Properties`(AOSP 것은 SAX에 기대어 쓸 수 없다.
  글로 읽고 쓰기만 새로 썼다), 주석·동적 대리 객체·제네릭 서명의 리플렉션(`java.lang.reflect.Proxy`
  등. AOSP 것은 런타임 안쪽(ART)에 기댄다. 밑은 Rust의 `annot.rs`·`reflect.rs`).
- 안드로이드 부품(`android.*`)은 AOSP 코드를 옮기지 않고 공개된 API 설명에 맞춰 직접
  쓴다: Rust로(`crates/meari-runtime/src/android/`) 또는 자바로(`core/java/android/`).
  `SensorManager.getRotationMatrix`·`getOrientation`의 계산도 API 설명의 식대로 새로 썼다.
- `java.io.File`은 AOSP 원본을 그대로 쓰되, 운영체제에 묻는 메서드들의 동작만 실행할
  때 Rust 구현으로 바꿔 끼운다 (`crates/meari-runtime/src/files.rs`). 소스는 고치지 않았다.
