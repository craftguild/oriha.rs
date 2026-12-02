import Foundation

enum OrihaRustBridge {
  static func versionInfo() -> [String: String] {
    let info = nativeBridgeVersionInfo()
    return [
      "version": info.version,
      "gitShortHash": info.gitShortHash,
    ]
  }

  static func prepareLayoutJson(_ inputJson: String) -> String {
    prepareMarkdownLayoutJson(inputJson: inputJson)
  }

  static func preparePatchJson(_ previousSnapshotJson: String?, _ inputJson: String) -> String {
    prepareMarkdownPatchJson(previousSnapshotJson: previousSnapshotJson, inputJson: inputJson)
  }

  static func prepareExportHtmlJson(_ inputJson: String, _ optionsJson: String?) -> String {
    prepareHtmlExportJson(inputJson: inputJson, optionsJson: optionsJson)
  }

  static func resolveSettingsJson(_ inputJson: String) -> String {
    resolveRenderSettingsJson(inputJson: inputJson)
  }

  static func renderPreparedJson(_ preparedJson: String, _ measureResultsJson: String) -> String {
    renderPreparedMarkdownJson(preparedJson: preparedJson, textMetricsJson: measureResultsJson)
  }

  static func renderPreparedPatchJson(_ preparedJson: String, _ measureResultsJson: String) -> String {
    renderPreparedMarkdownPatchJson(preparedJson: preparedJson, textMetricsJson: measureResultsJson)
  }

  static func renderPreparedExportHtmlJson(_ preparedJson: String, _ measureResultsJson: String) -> String {
    renderPreparedHtmlExportJson(preparedJson: preparedJson, textMetricsJson: measureResultsJson)
  }

}
