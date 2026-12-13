//! Pack manifest rules that go beyond the schema: the pack icon.

use crate::document::Reporter;
use crate::{LintResult, Severity};
use serde_json::Value;
use std::path::{Component, Path};

const ICON_EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "tga", "bmp"];

/// Mirrors FKDFSecurityPolicy in KDataForge: classes a script may never declare in `reflectionClasses` (host data,
/// files, console, network, admin, process control). The runtime drops the entry with a logged error; the linter
/// reports it up front. Subclasses of these are only known at runtime.
const DENIED_REFLECTION_CLASSES: [&str; 34] = [
    "/Script/Engine.KismetSystemLibrary",
    "/Script/Engine.BlueprintPlatformLibrary",
    "/Script/UMG.AsyncTaskDownloadImage",
    "/Script/Engine.SaveGame",
    "/Script/FactoryGame.FGSaveSystem",
    "/Script/FactoryGame.FGSaveSession",
    "/Script/FactoryGame.FGAlternativeSaveSubsystem",
    "/Script/FactoryGame.FGAlternativeSettingSaveGame",
    "/Script/Engine.GameUserSettings",
    "/Script/Engine.InputSettings",
    "/Script/FactoryGame.FGGameUserSettings",
    "/Script/FactoryGame.FGInputSettings",
    "/Script/FactoryGame.FGOnlineIntegrationSettings",
    "/Script/Engine.Console",
    "/Script/Engine.Commandlet",
    "/Script/FactoryGame.FGConsoleCommandManager",
    "/Script/FactoryGame.FGAdminInterface",
    "/Script/FactoryGame.FGDedicatedServerInterface",
    "/Script/FactoryGame.FGDedicatedServerGameModeComponentInterface",
    "/Script/FactoryGame.FGServerObject",
    "/Script/Engine.GameSession",
    "/Script/FactoryGame.FGGameSession",
    "/Script/FactoryGame.FGGameSessionOnline",
    "/Script/FactoryGame.FGCreateOfflineSessionPrompt",
    "/Script/FactoryGame.FGPlatformFunctionsSubsystem",
    "/Script/FactoryGame.FGPlatformPermissionSubsystem",
    "/Script/FactoryGame.FGPlatformTelemetryInformer",
    "/Script/Engine.Engine",
    "/Script/Engine.GameEngine",
    "/Script/FactoryGame.FGGameEngine",
    "/Script/Engine.NetDriver",
    "/Script/Engine.NetConnection",
    "/Script/Engine.BlueprintPathsLibrary",
    "/Script/RSS.RSSImageSubsystem",
];

/// Whole packages that are denied (case-insensitive prefix of the class path).
const DENIED_REFLECTION_PACKAGES: [&str; 18] = [
    "/script/http",
    "/script/httpserver",
    "/script/sockets",
    "/script/webbrowser",
    "/script/websockets",
    "/script/onlinesubsystem",
    "/script/onlineservices",
    "/script/eosshared",
    "/script/steamsockets",
    "/script/voicechat",
    "/script/netcore",
    "/script/packethandler",
    "/script/analytics",
    "/script/telemetry",
    "/script/blueprintfileutils",
    "/script/platformcrypto",
    "/script/mediaassets",
    "/script/mediautils",
];

/// Static function libraries: the runtime denies every `UBlueprintFunctionLibrary` that is not on the allowed list. The
/// linter cannot see class parents, so it checks the explicit lists below (generated, see
/// `Scripts/Tests/KDataForge/security_lists_sync.py` in the game repository; never edit by hand).
// BEGIN GENERATED blueprint function libraries (security_lists_sync.py)
#[cfg(test)]
const ALLOWED_REFLECTION_LIBRARIES: [&str; 9] = [
    "/script/engine.kismetarraylibrary",
    "/script/engine.kismetguidlibrary",
    "/script/engine.kismetmathlibrary",
    "/script/engine.kismetstringlibrary",
    "/script/engine.kismettextlibrary",
    "/script/gameplaytags.blueprintgameplaytaglibrary",
    "/script/kapi.kapigameplaytagfunctionlibrary",
    "/script/kbfl.kbfl_math",
    "/script/kprivatecodelib.kpclpoweroptionslib",
];

const DENIED_REFLECTION_LIBRARIES: [&str; 175] = [
    "/script/aimodule.aiblueprinthelperlibrary",
    "/script/aimodule.btfunctionlibrary",
    "/script/animationblueprintlibrary.animationattributeblueprintlibrary",
    "/script/animationblueprintlibrary.animationblueprintlibrary",
    "/script/animationblueprintlibrary.animposeextensions",
    "/script/animgraphruntime.animationstatemachinelibrary",
    "/script/animgraphruntime.animexecutioncontextlibrary",
    "/script/animgraphruntime.animnoderigidbodylibrary",
    "/script/animgraphruntime.blendlistbaselibrary",
    "/script/animgraphruntime.blendspacelibrary",
    "/script/animgraphruntime.blendspaceplayerlibrary",
    "/script/animgraphruntime.kismetanimationlibrary",
    "/script/animgraphruntime.layeredboneblendlibrary",
    "/script/animgraphruntime.linkedanimgraphlibrary",
    "/script/animgraphruntime.mirroranimlibrary",
    "/script/animgraphruntime.modifycurveanimlibrary",
    "/script/animgraphruntime.sequenceevaluatorlibrary",
    "/script/animgraphruntime.sequenceplayerlibrary",
    "/script/animgraphruntime.skeletalcontrollibrary",
    "/script/audiomixer.audiomixerblueprintlibrary",
    "/script/augmentedreality.arblueprintlibrary",
    "/script/augmentedreality.artraceresultlibrary",
    "/script/blueprinteditorlibrary.blueprinteditorlibrary",
    "/script/blutility.editorutilitylibrary",
    "/script/chaossolverengine.chaossolverengineblueprintlibrary",
    "/script/constraints.constraintsscriptinglibrary",
    "/script/contentbrowserdata.contentbrowseritemlibrary",
    "/script/contentbrowserdata.contentbrowseritempathextensions",
    "/script/engine.animationassetextensions",
    "/script/engine.animationattributeidentifierextensions",
    "/script/engine.animationcurveidentifierextensions",
    "/script/engine.animationdatamodelnotifiesextensions",
    "/script/engine.animnotifylibrary",
    "/script/engine.animnotifymirrorinspectionlibrary",
    "/script/engine.animnotifystatemachineinspectionlibrary",
    "/script/engine.audioparameterconversionstatics",
    "/script/engine.blueprintinstancedstructlibrary",
    "/script/engine.blueprintmaplibrary",
    "/script/engine.blueprintpathslibrary",
    "/script/engine.blueprintplatformlibrary",
    "/script/engine.blueprintsetlibrary",
    "/script/engine.builtinattributesextensions",
    "/script/engine.cachedanimdatalibrary",
    "/script/engine.cameralenseffectinterfaceclasssupportlibrary",
    "/script/engine.chaosblueprintlibrary",
    "/script/engine.constraintinstanceblueprintlibrary",
    "/script/engine.dataflowblueprintlibrary",
    "/script/engine.datatablefunctionlibrary",
    "/script/engine.debugdrawservice",
    "/script/engine.engineelementslibrary",
    "/script/engine.fieldnotificationlibrary",
    "/script/engine.gameplaystatics",
    "/script/engine.healthsnapshotblueprintlibrary",
    "/script/engine.importancesamplinglibrary",
    "/script/engine.inputdevicelibrary",
    "/script/engine.kismetinputlibrary",
    "/script/engine.kismetinternationalizationlibrary",
    "/script/engine.kismetmateriallibrary",
    "/script/engine.kismetnodehelperlibrary",
    "/script/engine.kismetrenderinglibrary",
    "/script/engine.kismetstringtablelibrary",
    "/script/engine.kismetsystemlibrary",
    "/script/engine.lightweightinstanceblueprintfunctionlibrary",
    "/script/engine.meshvertexpainterkismetlibrary",
    "/script/engine.netpushmodelhelpers",
    "/script/engine.physicsfieldstatics",
    "/script/engine.physicsobjectblueprintlibrary",
    "/script/engine.physicsthreadlibrary",
    "/script/engine.pluginblueprintlibrary",
    "/script/engine.rawanimsequencetrackextensions",
    "/script/engine.subsystemblueprintlibrary",
    "/script/engine.transformtrajectoryblueprintlibrary",
    "/script/engine.universalobjectlocatorscriptingextensions",
    "/script/engine.visualloggerkismetlibrary",
    "/script/engine.voipstatics",
    "/script/engine.worldpartitionblueprintlibrary",
    "/script/engine.worldpartitiondestructibleinhlodsupportlibrary",
    "/script/eyetracker.eyetrackerfunctionlibrary",
    "/script/factorygame.fgblueprintfunctionlibrary",
    "/script/factorygame.fgbuttonhintfunctionlibrary",
    "/script/factorygame.fgcombatfunctionlibrary",
    "/script/factorygame.fggamemodestatics",
    "/script/factorygame.fginputlibrary",
    "/script/factorygame.fginventorylibrary",
    "/script/factorygame.fglightweightbuildableblueprintlibrary",
    "/script/factorygame.fgmapblueprinthelper",
    "/script/factorygame.fgmapfunctionlibrary",
    "/script/factorygame.fgmaterialflowanalysisfunctionlibrary",
    "/script/factorygame.fgnetconstructionfunctionlibrary",
    "/script/factorygame.fgnetworklibrary",
    "/script/factorygame.fgoptionslibrary",
    "/script/factorygame.fgrailroadfunctionlibrary",
    "/script/factorygame.fgsignlibrary",
    "/script/factorygame.fgsplinemeshgenerationlibrary",
    "/script/factorygame.fgusersettinglibrary",
    "/script/factorygame.fgversionfunctionlibrary",
    "/script/factorygame.fgvirtualcursorfunctionlibrary",
    "/script/factorygame.fgvirtualkeyboardlibrary",
    "/script/foliage.foliagestatistics",
    "/script/foliageedit.proceduralfoliageeditorlibrary",
    "/script/functionaltesting.automationblueprintfunctionlibrary",
    "/script/functionaltesting.functionaltestingmanager",
    "/script/functionaltesting.functionaltestutilitylibrary",
    "/script/geometrycollectionengine.geometrycollectionblueprintlibrary",
    "/script/headmounteddisplay.handkeypointconversion",
    "/script/imagewritequeue.imagewriteblueprintlibrary",
    "/script/kbfl.kbfl_asset",
    "/script/kbfl.kbfl_configtools",
    "/script/kbfl.kbfl_player",
    "/script/kbfl.kbfl_util",
    "/script/kbfl.kbflcppinventoryhelper",
    "/script/kdataforge.kdfblueprintfunctionlibrary",
    "/script/kdataforge.kdfconfigblueprintlibrary",
    "/script/kdataforgeeditorui.kdfeditorblueprintlibrary",
    "/script/kdataforgeyaml.kdfyamlblueprintlibrary",
    "/script/kiconmakereditor.kiconmakerlibrary",
    "/script/klib.klanimationphaselibrary",
    "/script/kmodelerexporter.kmeblueprintlibrary",
    "/script/kprivatecodelib.kpclblueprintfunctionlib",
    "/script/kprivatecodelib.kpcldeliverytaskstatelib",
    "/script/kprivatecodelib.kpclfaxitannouncementslibrary",
    "/script/kprivatecodelib.kpclfaxithologramcostui",
    "/script/kprivatecodelib.kpclfaxitioblueprintlibrary",
    "/script/kprivatecodelib.kpclfaxitnetworkstatblueprintlibrary",
    "/script/kprivatecodelib.kpclhudnotificationlibrary",
    "/script/kprivatecodelib.kpcllinkerlibrary",
    "/script/kprivatecodelib.kpclrackuilibrary",
    "/script/kui.kuiblueprintfunctionlib",
    "/script/levelsequence.levelsequenceshotmetadatalibrary",
    "/script/materialeditor.materialeditinglibrary",
    "/script/mediaassets.mediablueprintfunctionlibrary",
    "/script/moviescene.builtindynamicbindingresolverlibrary",
    "/script/refinedrdlib.rrdlblueprintfunctionlibrary",
    "/script/refinedrdlib.rrdlfunctionstructurelib",
    "/script/refinedrdlib.rrdlinventorylibrary",
    "/script/refinedrdlib.rrdlschematiclibrary",
    "/script/rss.rss_math",
    "/script/rss.rssblueprintfunctionlibrary",
    "/script/rss.rssjsonserializer",
    "/script/runtimeassetcache.runtimeassetcachebphooks",
    "/script/satisfactoryplus.sfpmaxcounthologramhelper",
    "/script/satisfactoryplus.sfpwikiidlibrary",
    "/script/sbs.sbsapifunctionlibrary",
    "/script/sbs.sbswidgetcompatibility",
    "/script/sbseditor.sbsblueprintmigrationlibrary",
    "/script/sequencercore.sequencerviewmodelstructextensions",
    "/script/sequencerecorder.sequencerecorderblueprintlibrary",
    "/script/sml.blueprintassethelperlibrary",
    "/script/sml.blueprintlogginglibrary",
    "/script/sml.blueprintreflectionlibrary",
    "/script/sml.blueprintversionlibrary",
    "/script/sml.configvariablelibrary",
    "/script/sml.runtimeblueprintfunctionlibrary",
    "/script/sml.smlblueprintarraylibrary",
    "/script/sml.smlblueprintstringlibrary",
    "/script/sml.smlblueprintsystemlibrary",
    "/script/sml.smlblueprintwidgetlibrary",
    "/script/sml.smloptionslibrary",
    "/script/smleditor.editorblueprintfunctionlibrary",
    "/script/subobjectdatainterface.subobjectdatablueprintfunctionlibrary",
    "/script/svgdistancefield.svgdistancefieldgenerator",
    "/script/timemanagement.timemanagementblueprintlibrary",
    "/script/ueeditortoolkit.ueeditortoolkitlibrary",
    "/script/ueeditortoolkit.ueeditortoolkitmateriallibrary",
    "/script/ueeditortoolkit.ueeditortoolkitrelocationlibrary",
    "/script/ueeditortoolkit.ueeditortoolkitwidgetsnapshot",
    "/script/umg.slateblueprintlibrary",
    "/script/umg.userlistentrylibrary",
    "/script/umg.userobjectlistentrylibrary",
    "/script/umg.userwidgetfunctionlibrary",
    "/script/umg.widgetanimationhandlefunctionlibrary",
    "/script/umg.widgetblueprintlibrary",
    "/script/umg.widgetlayoutlibrary",
    "/script/unrealed.editorsubsystemblueprintlibrary",
    "/script/unrealed.udimtexturefunctionlibrary",
];
// END GENERATED blueprint function libraries

/// Mirrors FKDFSecurityPolicy::IsRemoteReference: text values that are or contain a URL, `file:`/`javascript:`/
/// `data:` reference or a UNC path are refused by the runtime everywhere (display texts included).
pub(crate) fn remote_reference(value: &str) -> Option<&'static str> {
    if value.chars().count() < 3 {
        return None;
    }
    // Normalise first: a leading zero-width or control character, or %5c / %2f, must not hide a UNC prefix.
    let normalized = normalize_for_scheme_scan(value);
    if normalized.starts_with("\\\\") || normalized.starts_with("//") {
        return Some("UNC paths are denied");
    }
    if has_scheme_separator(&normalized) {
        return Some("URLs with a scheme are denied");
    }
    if ["file:", "javascript:", "vbscript:"]
        .iter()
        .any(|token| find_scheme_token(&normalized, token, 0).is_some())
    {
        return Some("file and script URLs are denied");
    }
    let mut from = 0;
    while let Some(at) = find_scheme_token(&normalized, "data:", from) {
        let after = &normalized[at + 5..];
        let raster = [
            "image/png",
            "image/jpeg",
            "image/jpg",
            "image/webp",
            "image/gif",
            "image/bmp",
        ]
        .iter()
        .any(|kind| after.starts_with(kind));
        if !raster {
            return Some("data URLs other than raster images are denied");
        }
        from = at + 5;
    }
    None
}

fn normalize_for_scheme_scan(value: &str) -> String {
    let characters = value.chars().collect::<Vec<_>>();
    let mut normalized = String::with_capacity(value.len());
    let mut index = 0;
    while index < characters.len() {
        let character = characters[index];
        let hidden = character <= ' '
            || ('\u{7f}'..='\u{a0}').contains(&character)
            || character == '\u{ad}'
            || ('\u{200b}'..='\u{200f}').contains(&character)
            || ('\u{2028}'..='\u{202e}').contains(&character)
            || ('\u{2060}'..='\u{206f}').contains(&character)
            || character == '\u{feff}';
        index += 1;
        if hidden {
            continue;
        }
        if character == '%' && index + 1 < characters.len() {
            let code =
                format!("{}{}", characters[index], characters[index + 1]).to_ascii_lowercase();
            let decoded = match code.as_str() {
                "3a" => Some(':'),
                "2f" => Some('/'),
                "5c" => Some('\\'),
                _ => None,
            };
            if let Some(decoded) = decoded {
                normalized.push(decoded);
                index += 2;
                continue;
            }
        }
        normalized.extend(character.to_lowercase());
    }
    normalized
}

fn has_scheme_separator(normalized: &str) -> bool {
    let mut from = 0;
    while let Some(found) = normalized[from..].find("://") {
        let at = from + found;
        let scheme_length = normalized[..at]
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
            .count();
        if (2..=16).contains(&scheme_length) {
            return true;
        }
        from = at + 3;
    }
    false
}

/// Next `token` that is not preceded by a letter or digit ("profile:" and "metadata:" are ordinary text).
fn find_scheme_token(normalized: &str, token: &str, from: usize) -> Option<usize> {
    let mut start = from;
    while let Some(found) = normalized[start..].find(token) {
        let at = start + found;
        let preceded = normalized[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphanumeric());
        if !preceded {
            return Some(at);
        }
        start = at + 1;
    }
    None
}

/// Reports remote references in content values. Root schema metadata is only an editor hint.
pub(crate) fn check_text_values(
    reporter: &Reporter<'_>,
    index: usize,
    document: &Value,
    result: &mut LintResult,
) {
    fn walk(
        reporter: &Reporter<'_>,
        index: usize,
        value: &Value,
        pointer: &str,
        result: &mut LintResult,
    ) {
        match value {
            Value::String(text) => {
                if pointer == "/$schema"
                    && text.split_once("://").is_some_and(|(scheme, location)| {
                        (scheme.eq_ignore_ascii_case("https")
                            || scheme.eq_ignore_ascii_case("http"))
                            && !location.is_empty()
                            && !text.chars().any(char::is_whitespace)
                    })
                {
                    // Validation selects a registered schema by document kind and never resolves this URL.
                    return;
                }
                if let Some(reason) = remote_reference(text) {
                    reporter.emit(
                        result,
                        index,
                        pointer,
                        Severity::Error,
                        "semantic.denied-text-value",
                        format!("this value is denied by the KDataForge security policy: {reason}"),
                    );
                }
            }
            Value::Array(items) => {
                for (offset, item) in items.iter().enumerate() {
                    walk(
                        reporter,
                        index,
                        item,
                        &format!("{pointer}/{offset}"),
                        result,
                    );
                }
            }
            Value::Object(map) => {
                for (key, item) in map {
                    let key = key.replace('~', "~0").replace('/', "~1");
                    walk(reporter, index, item, &format!("{pointer}/{key}"), result);
                }
            }
            _ => {}
        }
    }
    walk(reporter, index, document, "", result);
}

/// Why a class path may not be declared in `reflectionClasses`, or `None` when the policy allows it.
pub(crate) fn denied_reflection_class(class: &str) -> Option<&'static str> {
    let lowered = class.to_ascii_lowercase();
    if DENIED_REFLECTION_CLASSES
        .iter()
        .any(|denied| denied.eq_ignore_ascii_case(class))
    {
        return Some(
            "the class reaches host files, console, network, administration or process control",
        );
    }
    if DENIED_REFLECTION_PACKAGES
        .iter()
        .any(|prefix| lowered.starts_with(prefix))
    {
        return Some("the package is network, platform or telemetry code");
    }
    if DENIED_REFLECTION_LIBRARIES
        .binary_search(&lowered.as_str())
        .is_ok()
    {
        return Some("the static library is not on the allowed list");
    }
    if let Some(name) = lowered.strip_prefix("/script/rss.") {
        if name.starts_with("rssapi")
            || name.contains("downloadimage")
            || name.contains("imagecache")
        {
            return Some("the class downloads from the network");
        }
    }
    None
}

/// Mirrors FKDFScriptPortablePath, including Windows aliases on every host.
fn script_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 1024
        && path.split('/').count() <= 32
        && path.split('/').all(|part| {
            let base = part.split('.').next().unwrap_or("").to_ascii_uppercase();
            let device = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                || (base.len() == 4
                    && (base.starts_with("COM") || base.starts_with("LPT"))
                    && matches!(base.as_bytes()[3], b'1'..=b'9'));
            !device
                && part.len() <= 255
                && part.starts_with(|ch: char| ch.is_ascii_alphanumeric())
                && !part.ends_with('.')
                && part
                    .chars()
                    .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
        })
}

pub(crate) fn check_scripts(reporter: &Reporter<'_>, document: &Value, result: &mut LintResult) {
    let Some(scripts) = document.get("scripts").and_then(Value::as_array) else {
        return;
    };
    let mut entries = std::collections::HashSet::new();
    for (index, script) in scripts.iter().enumerate() {
        let base = format!("/scripts/{index}");
        let mut issue = |pointer: String, message: &str| {
            reporter.emit(
                result,
                0,
                &pointer,
                Severity::Error,
                "semantic.script-policy",
                message,
            );
        };
        if let Some(entry) = script.get("entry").and_then(Value::as_str) {
            if !script_path(entry) {
                issue(format!("{base}/entry"), "script entry must be a portable relative path (no traversal, device names or empty segments)");
            } else if !entries.insert(entry) {
                issue(
                    format!("{base}/entry"),
                    "duplicate entry generates the same runtime script id",
                );
            }
            if script
                .get("language")
                .and_then(Value::as_str)
                .is_some_and(|language| language.trim().eq_ignore_ascii_case("kmods.typescript"))
                && entry != "scripts/main.ts"
            {
                issue(
                    format!("{base}/entry"),
                    "The kmods.typescript entry must be scripts/main.ts",
                );
            }
        }
        for key in ["reflectionClasses", "classes"] {
            for (offset, class) in script
                .get(key)
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .enumerate()
            {
                if class.as_str().is_some_and(|class| class.contains("..")) {
                    issue(
                        format!("{base}/{key}/{offset}"),
                        "reflection class paths cannot contain '..'",
                    );
                }
                if let Some(reason) = class.as_str().and_then(denied_reflection_class) {
                    issue(
                        format!("{base}/{key}/{offset}"),
                        &format!(
                            "this class is denied by the KDataForge security policy and is dropped at runtime: {reason}"
                        ),
                    );
                }
            }
        }
        let mut keys = std::collections::HashSet::new();
        let mut paths = std::collections::HashSet::new();
        for (offset, import) in script
            .get("imports")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
        {
            if let Some(key) = import.get("key").and_then(Value::as_str) {
                if key.ends_with('/') || key.contains("//") || !keys.insert(key) {
                    issue(
                        format!("{base}/imports/{offset}/key"),
                        "import key is invalid or duplicated",
                    );
                }
            }
            if let Some(path) = import.get("path").and_then(Value::as_str) {
                if !script_path(path) || !paths.insert(path.to_ascii_lowercase()) {
                    issue(
                        format!("{base}/imports/{offset}/path"),
                        "import path is invalid or collides under portable case folding",
                    );
                }
            }
        }
    }
}

/// `/Mount/Path/Asset.Asset` style object path of a texture.
fn texture_path_is_valid(path: &str) -> bool {
    let segments = path.split('/').skip(1).collect::<Vec<_>>();
    segments.len() >= 2
        && segments.iter().enumerate().all(|(index, segment)| {
            !segment.is_empty()
                && *segment != ".."
                && segment.chars().all(|ch| {
                    ch.is_ascii_alphanumeric()
                        || ch == '_'
                        || ch == '-'
                        || (ch == '.' && index + 1 == segments.len())
                })
                && (segment.matches('.').count() <= 1)
        })
}

/// Whether a relative path stays inside its folder (lexically).
fn stays_inside(relative: &str) -> bool {
    let path = Path::new(relative);
    if path.is_absolute() || relative.starts_with('/') {
        return false;
    }
    let mut chars = relative.chars();
    if let (Some(first), Some(':')) = (chars.next(), chars.next()) {
        if first.is_ascii_alphabetic() {
            return false;
        }
    }
    let mut depth = 0i32;
    for component in path.components() {
        match component {
            Component::Normal(_) => depth += 1,
            Component::ParentDir => {
                depth -= 1;
                if depth < 0 {
                    return false;
                }
            }
            Component::CurDir => {}
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

/// `pack.icon-*` rules. Existence and symlink checks run only when `pack_dir` is a real folder.
pub(crate) fn check_icon(
    reporter: &Reporter<'_>,
    index: usize,
    document: &Value,
    pack_dir: Option<&Path>,
    result: &mut LintResult,
) {
    let Some(icon) = document
        .get("icon")
        .and_then(Value::as_str)
        .filter(|icon| !icon.is_empty())
    else {
        return;
    };
    let mut emit = |severity: Severity, code: &str, message: String| {
        reporter.emit(result, index, "/icon", severity, code, message);
    };
    if icon.starts_with('/') {
        if !texture_path_is_valid(icon) {
            emit(
                Severity::Warning,
                "pack.icon-path",
                format!("{icon:?} is not a valid texture object path (expected /Mount/Folder/Asset.Asset)"),
            );
        }
        return;
    }
    let normalized = icon.replace('\\', "/");
    if !stays_inside(&normalized) {
        emit(
            Severity::Error,
            "pack.icon-escape",
            "the icon must be a file inside the pack folder".into(),
        );
        return;
    }
    let extension = Path::new(&normalized)
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !ICON_EXTENSIONS.contains(&extension.as_str()) {
        emit(
            Severity::Error,
            "pack.icon-format",
            "the icon must be a png, jpg, jpeg, tga or bmp file (or a /Game/... texture path)"
                .into(),
        );
        return;
    }
    let Some(dir) = pack_dir.filter(|dir| dir.is_dir()) else {
        return;
    };
    let candidate = dir.join(&normalized);
    if !candidate.is_file() {
        emit(
            Severity::Error,
            "pack.icon-missing",
            format!("icon file {icon:?} does not exist in the pack folder"),
        );
        return;
    }
    let resolved = dunce::canonicalize(&candidate).ok();
    let root = dunce::canonicalize(dir).ok();
    if let (Some(resolved), Some(root)) = (resolved, root) {
        if !resolved.starts_with(&root) {
            emit(
                Severity::Error,
                "pack.icon-symlink",
                "the icon resolves outside the pack folder through a symbolic link".into(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texture_paths() {
        assert!(texture_path_is_valid("/Game/UI/Icon.Icon"));
        assert!(texture_path_is_valid(
            "/KDataForge/GenAssets/KDFSample.Gen_Icon"
        ));
        assert!(!texture_path_is_valid("/Game"));
        assert!(!texture_path_is_valid("/Game/UI Icon/Icon.Icon"));
        assert!(!texture_path_is_valid("/Game//Icon"));
        assert!(!texture_path_is_valid("/Game/../Icon"));
        assert!(!texture_path_is_valid("/Game/A.B.C"));
    }

    #[test]
    fn remote_text_values() {
        assert!(remote_reference("see https://example.invalid/x").is_some());
        assert!(remote_reference("HTTP://EXAMPLE.INVALID").is_some());
        assert!(remote_reference("h t t p s : / / example.invalid").is_some());
        assert!(remote_reference("https%3a%2f%2fexample.invalid").is_some());
        assert!(remote_reference("file:///C:/Windows/win.ini").is_some());
        assert!(remote_reference("\\\\host\\share").is_some());
        assert!(remote_reference("//host/share").is_some());
        assert!(remote_reference("data:text/html;base64,AAAA").is_some());
        assert!(remote_reference("data:image/png;base64,AAAA").is_none());
        assert!(remote_reference("data:image/svg+xml;base64,AAAA").is_some());
        assert!(remote_reference("\u{200b}\\\\host\\share").is_some());
        assert!(remote_reference("%5c%5chost%5cshare").is_some());
        assert!(remote_reference("\u{200b}//host/share").is_some());
        assert!(remote_reference("Profile: Metadata: mobile: Iron Ingot").is_none());
        assert!(
            remote_reference("/Game/FactoryGame/Recipes/Recipe_IngotIron.Recipe_IngotIron_C")
                .is_none()
        );
        assert!(remote_reference("Iron Ingot").is_none());
    }

    #[test]
    fn denied_reflection_classes() {
        assert!(denied_reflection_class("/Script/Engine.KismetSystemLibrary").is_some());
        assert!(denied_reflection_class("/script/engine.kismetsystemlibrary").is_some());
        assert!(denied_reflection_class("/Script/HTTP.HttpRequest").is_some());
        assert!(denied_reflection_class("/Script/OnlineSubsystemSteam.SteamSession").is_some());
        assert!(denied_reflection_class("/Script/RSS.RssApiClient").is_some());
        assert!(denied_reflection_class("/Script/FactoryGame.FGAdminInterface").is_some());
        assert!(denied_reflection_class("/Script/Engine.BlueprintPathsLibrary").is_some());
        assert!(denied_reflection_class("/Script/MediaAssets.FileMediaSource").is_some());
        assert!(
            denied_reflection_class("/Script/FactoryGame.FGBlueprintFunctionLibrary").is_some()
        );
        assert!(denied_reflection_class("/Script/Engine.GameplayStatics").is_some());
        assert!(denied_reflection_class("/Script/KBFL.KBFL_ConfigTools").is_some());
        assert!(denied_reflection_class("/Script/KBFL.KBFL_Asset").is_some());
        // Classes whose name merely ends in "Library" are not function libraries.
        assert!(denied_reflection_class("/Script/FactoryGame.FGIconLibrary").is_none());
        assert!(denied_reflection_class("/Script/FactoryGame.FGFoliageLibrary").is_none());
        assert!(denied_reflection_class("/Script/Engine.KismetMathLibrary").is_none());
        assert!(denied_reflection_class("/Script/KBFL.KBFL_Math").is_none());
        assert!(denied_reflection_class("/Script/FactoryGame.FGCheatManager").is_none());
        assert!(denied_reflection_class("/Script/FactoryGame.FGPlayerSettings").is_none());
        assert!(denied_reflection_class("/Script/FactoryGame.FGHologram").is_none());
        assert!(denied_reflection_class("/Script/Engine.Actor").is_none());
        assert!(denied_reflection_class("/Script/RSS.RSSBuildableSign").is_none());
    }

    #[test]
    fn function_library_lists_are_sorted_and_disjoint() {
        assert!(DENIED_REFLECTION_LIBRARIES
            .windows(2)
            .all(|pair| pair[0] < pair[1]));
        for allowed in ALLOWED_REFLECTION_LIBRARIES {
            assert!(DENIED_REFLECTION_LIBRARIES.binary_search(&allowed).is_err());
            assert!(denied_reflection_class(allowed).is_none());
        }
    }

    #[test]
    fn containment() {
        assert!(stays_inside("icon.png"));
        assert!(stays_inside("art/../icon.png"));
        assert!(!stays_inside("../icon.png"));
        assert!(!stays_inside("C:/icon.png"));
        assert!(!stays_inside("art/../../icon.png"));
    }
}
