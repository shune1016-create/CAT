#!/usr/bin/env python3
"""tauri android init 이 만든 app/build.gradle.kts 에 릴리스 서명 설정을 넣는다 (CI 에서 씀).
keystore.properties (storeFile, password, keyAlias) 는 gen/android/ 에 있어야 한다."""
import sys, re
p = sys.argv[1]
s = open(p, encoding="utf-8").read()
if "keystore.properties" in s:
    sys.exit(0)
if "import java.io.FileInputStream" not in s:
    s = "import java.io.FileInputStream\n" + s
sign = '''
    signingConfigs {
        create("release") {
            val keystorePropertiesFile = rootProject.file("keystore.properties")
            val keystoreProperties = Properties()
            if (keystorePropertiesFile.exists()) {
                keystoreProperties.load(FileInputStream(keystorePropertiesFile))
            }
            keyAlias = keystoreProperties["keyAlias"] as String
            keyPassword = keystoreProperties["password"] as String
            storeFile = file(keystoreProperties["storeFile"] as String)
            storePassword = keystoreProperties["password"] as String
        }
    }
'''
s, n = re.subn(r'(android\s*\{\n)', r'\1' + sign.replace('\\', '\\\\'), s, count=1)
assert n == 1, "android { 블록을 못 찾음"
s, n = re.subn(r'(getByName\("release"\)\s*\{\n)', r'\1            signingConfig = signingConfigs.getByName("release")\n', s, count=1)
assert n == 1, "release 빌드 타입을 못 찾음"
if "import java.util.Properties" not in s:
    s = "import java.util.Properties\n" + s
open(p, "w", encoding="utf-8").write(s)
print("서명 설정 넣음:", p)
