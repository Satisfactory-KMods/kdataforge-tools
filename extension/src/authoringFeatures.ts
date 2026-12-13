import * as path from 'node:path'
import * as vscode from 'vscode'
import { buildFormModel, planFormEdit } from './contentForms/formModel'
import { contentFormHtml } from './contentForms/webview'
import { previewText } from './contentPreview'
import type { StructuredDiagnostic } from './diagnosticExport'
import { exportDiagnosticsJson, exportDiagnosticsSarif } from './diagnosticExport'

type Request = (method: string, params: unknown) => Promise<unknown>
function diagnostic(item: vscode.Diagnostic, uri: vscode.Uri): StructuredDiagnostic {
  const code = typeof item.code === 'object' ? item.code.value : item.code
  return {
    severity: item.severity,
    code: String(code ?? 'unknown'),
    message: item.message,
    file: uri.fsPath,
    source: item.source,
    range: {
      start: { line: item.range.start.line, character: item.range.start.character },
      end: { line: item.range.end.line, character: item.range.end.character },
    },
  }
}

async function writeExport(kind: 'json' | 'sarif'): Promise<void> {
  const rows = vscode.languages
    .getDiagnostics()
    .flatMap(([uri, items]) => items.map((item) => diagnostic(item, uri)))
  const uri = await vscode.window.showSaveDialog({
    filters: kind === 'json' ? { JSON: ['json'] } : { SARIF: ['sarif', 'json'] },
    defaultUri: vscode.Uri.file(
      path.join(
        vscode.workspace.workspaceFolders?.[0]?.uri.fsPath ?? '',
        `kdf-diagnostics.${kind}`,
      ),
    ),
  })
  if (!uri) return
  await vscode.workspace.fs.writeFile(
    uri,
    Buffer.from(kind === 'json' ? exportDiagnosticsJson(rows) : exportDiagnosticsSarif(rows)),
  )
}

export function registerAuthoringFeatures(
  context: vscode.ExtensionContext,
  request: Request,
): vscode.Disposable[] {
  const disposables: vscode.Disposable[] = [
    vscode.commands.registerCommand('kdf.diagnostics.exportJson', () => writeExport('json')),
    vscode.commands.registerCommand('kdf.diagnostics.exportSarif', () => writeExport('sarif')),
    vscode.commands.registerCommand('kdf.why', async () => {
      const editor = vscode.window.activeTextEditor
      if (!editor) return
      const result = await request('kdf/why', {
        textDocument: { uri: editor.document.uri.toString(), version: editor.document.version },
        position: {
          line: editor.selection.active.line,
          character: editor.selection.active.character,
        },
      })
      const document = await vscode.workspace.openTextDocument({
        language: 'json',
        content: JSON.stringify(result, null, 2),
      })
      await vscode.window.showTextDocument(document, { preview: true })
    }),
    vscode.commands.registerCommand('kdf.previewValue', async () => {
      const editor = vscode.window.activeTextEditor
      if (!editor) return
      const selected = editor.document.getText(editor.selection)
      let value: unknown = selected
      try {
        value = JSON.parse(selected)
      } catch {}
      const preview = previewText(value, [])
      await vscode.window.showInformationMessage(
        preview.text || (preview.state === 'unresolved' ? preview.reason : 'No preview'),
      )
    }),
    vscode.window.registerCustomEditorProvider(
      'kdf.contentForm',
      {
        async resolveCustomTextEditor(document, panel) {
          const kind = path.basename(document.fileName).split('.').at(-2) ?? 'pack'
          const response = (await request('kdf/effectiveSchema', {
            kind,
            textDocument: { uri: document.uri.toString(), version: document.version },
          })) as { schema?: unknown; resources?: Record<string, unknown> }
          const schemas = { ...(response.resources ?? {}), [kind]: response.schema } as Record<
            string,
            never
          >
          const model = buildFormModel(
            document.getText(),
            document.uri.toString(),
            document.version,
            0,
            schemas,
          )
          const nonce = Buffer.from(crypto.getRandomValues(new Uint8Array(24))).toString(
            'base64url',
          )
          panel.webview.options = {
            enableScripts: true,
            localResourceRoots: [vscode.Uri.joinPath(context.extensionUri, 'media')],
          }
          panel.webview.html = contentFormHtml(
            panel.webview.cspSource,
            nonce,
            panel.webview
              .asWebviewUri(vscode.Uri.joinPath(context.extensionUri, 'media', 'content-form.css'))
              .toString(),
            panel.webview
              .asWebviewUri(vscode.Uri.joinPath(context.extensionUri, 'media', 'content-form.js'))
              .toString(),
          )
          panel.webview.postMessage({ type: 'model', value: model })
          panel.webview.onDidReceiveMessage(async (message) => {
            const current = await vscode.workspace.openTextDocument(document.uri)
            const planned = planFormEdit(
              current.getText(),
              current.uri.toString(),
              current.version,
              schemas,
              message,
            )
            const edit = new vscode.WorkspaceEdit()
            edit.replace(
              current.uri,
              new vscode.Range(current.positionAt(planned.start), current.positionAt(planned.end)),
              planned.text,
            )
            if (!(await vscode.workspace.applyEdit(edit)))
              throw new Error('Content form edit was rejected')
          })
        },
      },
      {
        supportsMultipleEditorsPerDocument: false,
        webviewOptions: { retainContextWhenHidden: false },
      },
    ),
  ]
  context.subscriptions.push(...disposables)
  return disposables
}
