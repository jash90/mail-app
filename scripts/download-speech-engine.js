/* global __dirname */
// Puts the sherpa-onnx binaries into modules/speech-engine after an install.
// Stay on 1.13.4: it is the last release with an iOS framework that still has
// espeak-ng, and the Piper voices cannot speak without espeak-ng.
const { execFileSync } = require('child_process');
const crypto = require('crypto');
const fs = require('fs');
const os = require('os');
const path = require('path');

const VERSION = '1.13.4';
const RELEASE = `https://github.com/k2-fsa/sherpa-onnx/releases/download/v${VERSION}`;
const MODULE_DIR = path.join(__dirname, '..', 'modules', 'speech-engine');
const ANDROID_ABIS = ['arm64-v8a', 'armeabi-v7a', 'x86_64'];

const ANDROID = {
  name: 'Android library',
  file: `sherpa-onnx-static-link-onnxruntime-${VERSION}.aar`,
  sha256: 'dc5ac19a28dee3bffc5e5a5d50cb6afa977703fc4a7ee535a308506990fdd295',
  outputs: ['android/libs', 'android/jniLibs'],
  place(unpacked) {
    copy(`${unpacked}/classes.jar`, 'android/libs/sherpa-onnx.jar');
    for (const abi of ANDROID_ABIS) {
      copy(`${unpacked}/jni/${abi}`, `android/jniLibs/${abi}`);
    }
  },
};

const IOS = {
  name: 'iOS frameworks',
  file: `sherpa-onnx-v${VERSION}-ios.tar.bz2`,
  sha256: '596f33bff80046a52144745745fe54d55e8b23659d92209f5ab7d94c1259fe6d',
  outputs: ['ios/Frameworks'],
  place(unpacked) {
    const frameworks = 'ios/Frameworks';
    copy(
      `${unpacked}/build-ios/sherpa-onnx.xcframework`,
      `${frameworks}/sherpa-onnx.xcframework`,
    );
    copy(
      fs.realpathSync(
        `${unpacked}/build-ios/ios-onnxruntime/onnxruntime.xcframework`,
      ),
      `${frameworks}/onnxruntime.xcframework`,
    );
    // Lets Swift import the C functions
    for (const slice of ['ios-arm64', 'ios-arm64_x86_64-simulator']) {
      fs.writeFileSync(
        path.join(
          MODULE_DIR,
          `${frameworks}/sherpa-onnx.xcframework/${slice}/Headers/module.modulemap`,
        ),
        'module SherpaOnnxC {\n  header "sherpa-onnx/c-api/c-api.h"\n  export *\n}\n',
      );
    }
  },
};

function copy(from, to) {
  fs.cpSync(from, path.join(MODULE_DIR, to), { recursive: true });
}

function getMarker({ outputs }) {
  return path.join(MODULE_DIR, outputs[0], '.sha256');
}

function isInstalled(archive) {
  const marker = getMarker(archive);
  return (
    fs.existsSync(marker) && fs.readFileSync(marker, 'utf8') === archive.sha256
  );
}

function install(archive) {
  if (isInstalled(archive)) {
    console.log(`[speech-engine] ${archive.name} ${VERSION} already present.`);
    return;
  }

  const workDir = fs.mkdtempSync(path.join(os.tmpdir(), 'speech-engine-'));
  try {
    console.log(`[speech-engine] Downloading ${archive.name} ${VERSION}...`);
    const file = path.join(workDir, archive.file);
    execFileSync('curl', [
      '-fsSL',
      '--retry',
      '3',
      '-o',
      file,
      `${RELEASE}/${archive.file}`,
    ]);

    const sha256 = crypto
      .createHash('sha256')
      .update(fs.readFileSync(file))
      .digest('hex');
    if (sha256 !== archive.sha256) {
      throw new Error(`${archive.file} has an unexpected checksum: ${sha256}`);
    }

    const unpacked = path.join(workDir, 'unpacked');
    fs.mkdirSync(unpacked);
    if (archive.file.endsWith('.tar.bz2')) {
      execFileSync('tar', ['-xjf', file, '-C', unpacked]);
    } else {
      execFileSync('unzip', ['-q', file, '-d', unpacked]);
    }
    for (const output of archive.outputs) {
      fs.rmSync(path.join(MODULE_DIR, output), {
        recursive: true,
        force: true,
      });
    }
    archive.place(unpacked);
    fs.writeFileSync(getMarker(archive), archive.sha256);
  } finally {
    fs.rmSync(workDir, { recursive: true, force: true });
  }
}

try {
  install(ANDROID);
  install(IOS);
} catch (error) {
  console.error('[speech-engine] Could not install:', error.message);
  process.exit(1);
}
