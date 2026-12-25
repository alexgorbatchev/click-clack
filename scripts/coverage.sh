# Run against a dedicated emulator under a separate application ID.
fetch() {
    local jar=.cache/$1-0.8.16.jar
    mkdir -p .cache
    if [[ ! -f $jar ]]; then
        curl -fsSL "https://repo.maven.apache.org/maven2/org/jacoco/org.jacoco.$1/0.8.16/org.jacoco.$1-0.8.16-$2.jar" -o "$work/$1.jar"
        mv "$work/$1.jar" "$jar"
    fi
    echo "$3  $jar" | shasum -a256 -c -
}
prepare() {
    [[ $1 == emulator-* ]] || { echo "Provide a dedicated Android emulator serial" >&2; exit 1; }
    device=(adb -s "$1")
    package=com.alexgorbatchev.clickclack.tests
    if "${device[@]}" shell pm path "$package" | grep -q package:; then
        echo "Test package already exists on $1" >&2; exit 1
    fi
    fetch cli nodeps 1f2a806225623fbd9f53d1ee0e42a6975323de0adebe01c12fc464ed147d756a
    fetch agent runtime 37ae2f374ad77e85c59c6e5b46565226c3ac3cb460ac19de0bcb844ac2f43e33
    apk=$work/test.apk
    manifest=$work/AndroidManifest.xml
    sed -e "s/package=\"com.alexgorbatchev.clickclack\"/package=\"$package\"/" \
        -e 's/<application /<application android:debuggable="true" android:usesCleartextTraffic="true" /' \
        -e 's|https://github.com/alexgorbatchev/click-clack/releases/latest/download/update.json|http://127.0.0.1:38542/update.json|' \
        -e 's/android:name=".Game"/android:name="com.alexgorbatchev.clickclack.PlayTest"/' AndroidManifest.xml >"$manifest"
    mkdir -p "$work/gen/com/alexgorbatchev/clickclack"
}
instrument() {
    local dir=com/alexgorbatchev/clickclack
    mkdir -p "$work/code/$dir" "$work/tests"
    find "$work/classes/$dir" -name "*.class" ! -name "R.class" ! -name 'R$*.class' -exec cp {} "$work/code/$dir/" \;
    java -jar .cache/cli-0.8.16.jar instrument "$work/code" --dest "$work/instrumented"
    javac --release 11 -classpath "$platform:$work/classes:.cache/agent-0.8.16.jar" -d "$work/tests" tests/*.java
    local resources=("$work/classes/$dir/R.class" "$work/classes/$dir"/'R$'*.class)
    inputs=("$work/instrumented/$dir"/*.class "${resources[@]}" "$work/tests/$dir"/*.class .cache/agent-0.8.16.jar)
}
run_tests() {
    before_size=$("${device[@]}" shell wm size | awk '/Override size:/ {print $3}')
    before_density=$("${device[@]}" shell wm density | awk '/Override density:/ {print $3}')
    "${device[@]}" install "$apk"
    trap '"${device[@]}" uninstall "$package" || true; "${device[@]}" shell "wm size ${before_size:-reset}; wm density ${before_density:-reset}"; rm -rf "$work"' EXIT
    "${device[@]}" shell "wm size 1080x2342; wm density 399; input keyevent WAKEUP; wm dismiss-keyguard"
    playthrough false
    "${device[@]}" shell run-as "$package" rm files/result
    playthrough true
    "${device[@]}" exec-out run-as "$package" cat files/coverage.exec >"$work/coverage.exec"
    java -jar .cache/cli-0.8.16.jar report "$work/coverage.exec" --classfiles "$work/code" --xml .state/coverage.xml --html .state/coverage
    check_coverage
}
playthrough() {
    "${device[@]}" shell am start -W -n "$package/com.alexgorbatchev.clickclack.PlayTest" --ez fallback "${TEST_GL:-false}" --ez reopen "$1"
    for ((i=0;i<160;i++)); do
        if ! "${device[@]}" shell pidof "$package" >/dev/null; then break; fi
        if "${device[@]}" shell run-as "$package" test -f files/result; then break; fi
        sleep .25
    done
    "${device[@]}" shell run-as "$package" test -f files/result || { echo "Playthrough did not finish" >&2; "${device[@]}" logcat -d -t 100 -s AndroidRuntime gpui_mobile ClickClack; exit 1; }
    "${device[@]}" exec-out run-as "$package" cat files/result >"$work/result"
    cat "$work/result"
    grep -qx PASS "$work/result"
}
check_coverage() {
    for type in LINE METHOD; do
        count="/report/counter[@type='$type']"
        percent=$(xmllint --xpath "floor(100 * $count/@covered div ($count/@missed + $count/@covered))" .state/coverage.xml)
        echo "$type $percent%"
        (( percent >= 90 )) || exit 1
    done
}
