# Run against a dedicated emulator under a separate application ID.
fetch() {
    local jar=.cache/$1.jar
    mkdir -p .cache
    if [[ ! -f $jar ]]; then
        curl -fsSL "https://repo.maven.apache.org/maven2/org/jacoco/org.jacoco.$1/0.8.13/org.jacoco.$1-0.8.13-$2.jar" -o "$work/$1.jar"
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
    fetch cli nodeps 8f748683833d4dc4d72cea5d6b43f49344687b831e0582c97bcb9b984e3de0a3
    fetch agent runtime 47e700ccb0fdb9e27c5241353f8161938f4e53c3561dd35e063c5fe88dc3349b
    apk=$work/test.apk
    manifest=$work/AndroidManifest.xml
    sed -e "s/package=\"com.alexgorbatchev.clickclack\"/package=\"$package\"/" \
        -e 's/<application /<application android:debuggable="true" /' \
        -e 's/android:name=".Game"/android:name="com.alexgorbatchev.clickclack.PlayTest"/' AndroidManifest.xml >"$manifest"
    mkdir -p "$work/gen/com/alexgorbatchev/clickclack"
}
instrument() {
    local dir=com/alexgorbatchev/clickclack
    mkdir -p "$work/code/$dir" "$work/tests"
    find "$work/classes/$dir" -name "*.class" ! -name "R.class" ! -name 'R$*.class' -exec cp {} "$work/code/$dir/" \;
    java -jar .cache/cli.jar instrument "$work/code" --dest "$work/instrumented"
    javac --release 11 -classpath "$platform:$work/classes:.cache/agent.jar" -d "$work/tests" tests/*.java
    local resources=("$work/classes/$dir/R.class" "$work/classes/$dir"/'R$'*.class)
    inputs=("$work/instrumented/$dir"/*.class "${resources[@]}" "$work/tests/$dir"/*.class .cache/agent.jar)
}
run_tests() {
    "${device[@]}" install "$apk"
    trap '"${device[@]}" uninstall "$package"; rm -rf "$work"' EXIT
    "${device[@]}" shell am start -W "$package/com.alexgorbatchev.clickclack.PlayTest"
    for ((i=0;i<40;i++)); do
        if "${device[@]}" shell run-as "$package" test -f files/result; then break; fi
        sleep .25
    done
    "${device[@]}" shell run-as "$package" test -f files/result || { echo "Playthrough did not finish" >&2; exit 1; }
    "${device[@]}" exec-out run-as "$package" cat files/result >"$work/result"
    cat "$work/result"
    "${device[@]}" exec-out run-as "$package" cat files/coverage.exec >"$work/coverage.exec"
    java -jar .cache/cli.jar report "$work/coverage.exec" --classfiles "$work/code" --xml .state/coverage.xml --html .state/coverage
    grep -qx PASS "$work/result"
    for type in LINE METHOD; do
        count="/report/counter[@type='$type']"
        percent=$(xmllint --xpath "floor(100 * $count/@covered div ($count/@missed + $count/@covered))" .state/coverage.xml)
        echo "$type $percent%"
        (( percent >= 90 )) || exit 1
    done
}
