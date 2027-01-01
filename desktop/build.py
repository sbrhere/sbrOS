"""Personal build helper. Requires 64-bit Windows, Python 3.9+, MSVC Rust,
VS 2022 Desktop development with C++ and Windows SDK. No installation or publication.
Review WacOS LICENSE before building. Official updates may replace local changes.
"""
import os, re, shutil, subprocess, sys, tempfile, urllib.request, zipfile
from pathlib import Path

REV = 'a3b23a4c0bf41bf5ab3d21323777216c496dc336'
URL = 'https://codeload.github.com/renzyxreal/WacOS/zip/' + REV
OFF = {
 'siri': {
 'acha_codex':'None','modelos_codex':'Vec::new()','tem_claude':'false',
 'pronta':'false','abrir':'','aberta':'false','perguntar':'','perguntar_com':'',
 'foto':'','pergunta_ilha':'(String::from("Assistant disabled"), true)',
 'agente_api_ativo':'false','claude_prepara':'','fala_enquanto_escreve':'','teste_ia':'1'},
 'papel_din': {
 'mostrando':'false','parado':'None','e_classe':'false','recebido':'false',
 'motor_processo':'1','heic_processo':'1','ajustes_mudaram':'','mesa_mexeu':'',
 'parar':'','tique':'','tique_depois':'','mesa_vai_aparecer':'','teste':'1'}
}

def change(text, pattern, replacement):
    result, n = re.subn(pattern, replacement, text, flags=re.M)
    if n != 1:
        raise ValueError('Unexpected source layout for ' + pattern)
    return result

def prepare(root):
    src = root/'rust-teste'/'shell'/'src'
    read = lambda p: p.read_text(encoding='utf-8')
    main = read(src/'main.rs')
    for name in ['siri_ondas','papel_din_motor','papel_din_formatos']:
        main = change(main, '^mod '+name+';.*$', '')
    writes = {'main.rs':main}
    for module, funcs in OFF.items():
        files = [module+'.rs']
        if module=='siri':
            files.extend(['siri_claude_aberto.rs','siri_agente_api.rs'])
        code = '\n'.join(read(src/f) for f in files)
        lines = ['#![allow(unused_variables, dead_code)]']
        for fn, value in funcs.items():
            sig, = re.findall(r'^pub fn '+fn+r'\([^\n{]*\{',code,re.M)
            lines.append(sig+' '+value+' }')
        writes[module+'.rs']='\n'.join(lines)+'\n'
    island = read(src/'ilha.rs')
    for flag in ['on','voz','palavra']:
        island = change(island, r'^        a\.'+flag+r' = shell::setting\("ilha_ia[^\n]+;', '        a.'+flag+' = false;')
    island = change(island, r'^    st.claude_on = shell::setting.*;', '    st.claude_on = false;')
    island = change(island, r'shell::setting\("ilha", "0"\)', 'shell::setting("ilha", "1")')
    writes['ilha.rs']=island
    writes['leve.rs']=change(read(src/'leve.rs'),r'^    let modo = shell::setting\("modo_leve".*?;', '    let modo = String::from("1");')
    for name,data in writes.items():
        (src/name).write_bytes(data.encode())
    manifest = src.parent/'Cargo.toml'
    manifest.write_bytes(change(read(manifest),r'^webview2-com = .*$', '').encode())
    build = root/'rust-teste'/'build-rust.ps1'
    ps = read(build).replace("-ExecutionPolicy Bypass ", "")
    for key, value in [('pdbCommit',repr(REV[:8])), ('principal','$repo'), ('sha',repr(REV[:8]))]:
        ps=change(ps, r'^\$'+key+r' = .*git -C .*$', '$'+key+' = '+value)
    ps=change(ps,r'^robocopy .*recursos.*papeis.*$', '# No interactive wallpaper pack.')
    ps=change(ps,r'^(    & cargo build @perfil --workspace) @fora$',r'\1 --exclude wacos-safari @fora')
    ps=change(ps,r'^(    & powershell .*recursos.ps1.*)$',r'\1\n    if ($LASTEXITCODE) { throw "Resource generation failed" }')
    build.write_bytes(ps.encode())
    print('Ready: light mode, Island default on. Island AI and Claude off. No Siri or live wallpaper engine in the shell.')

def extract(archive, dest):
    with zipfile.ZipFile(archive) as z:
        if z.comment.strip().decode()!=REV:
            raise ValueError('Unexpected GitHub revision')
        z.extractall(dest)
    root, = [f for f in dest.iterdir() if f.is_dir()]
    prepare(root)
    return root

def preflight():
    if os.name!='nt' or sys.version_info<(3,9):
        raise RuntimeError('Windows x64 with Python 3.9+ required.')
    missing=[]
    if not all(shutil.which(t) for t in ['rustup','cargo']):
        missing.append('Rust MSVC: https://rustup.rs')
    pf=Path(os.environ['ProgramFiles(x86)'])
    vs=pf/'Microsoft Visual Studio/Installer/vswhere.exe'
    if not vs.exists() or not subprocess.check_output([str(vs),'-latest','-products','*','-requires','Microsoft.VisualStudio.Component.VC.Tools.x86.x64','-property','installationPath']).strip():
        missing.append('Visual Studio Build Tools with Desktop development with C++ (MSVC x64/x86)')
    if not list((pf/'Windows Kits/10/bin').glob('*/x64/rc.exe')):
        missing.append('Windows 10/11 SDK via Visual Studio Installer')
    policy=subprocess.check_output(['powershell.exe','-NoProfile','-Command','Get-ExecutionPolicy'],text=True).strip()
    if policy=='Restricted':
        scopes=subprocess.check_output(['powershell.exe','-NoProfile','-Command',"(Get-ExecutionPolicy -List | Where-Object { $_.ExecutionPolicy -ne 'Undefined' }).Count"],text=True).strip()
        if scopes=='0':
            policy='RemoteSigned'
    if policy in ('Restricted','AllSigned'):
        raise RuntimeError('PowerShell policy '+policy+' blocks the upstream unsigned build script. No system policy was changed.')
    if missing:
        raise RuntimeError('Missing tools. Install and reopen START.cmd.\n  '+'\n  '.join(missing))

    return policy

def run():
    policy=preflight()
    base=Path(__file__).resolve().parent
    root=base/('local-'+REV[:8])
    print('Personal use only. Review https://github.com/renzyxreal/WacOS/blob/'+REV+'/LICENSE')
    print('Free disk space here: %.1f GiB.'%(shutil.disk_usage(base).free/2**30))
    print('Downloads upstream code, adds Rust MSVC targets and builds locally with one Cargo job.')
    print('No automatic installation. Do not run as administrator.')
    if input('Continue? [y/N] ').strip().lower()!='y':
        return
    env=dict(os.environ,CARGO_BUILD_JOBS='1',RUSTUP_TOOLCHAIN='stable-x86_64-pc-windows-msvc',WACOS_EDICAO_UNICA='1')
    def call(*args,cwd=base):
        subprocess.run(args,check=True,env=env,cwd=cwd)
    installed=subprocess.check_output(['rustup','toolchain','list'],text=True)
    if env['RUSTUP_TOOLCHAIN'] not in installed.split():
        call('rustup','toolchain','install',env['RUSTUP_TOOLCHAIN'],'--profile','minimal')
    call('rustup','target','add','i686-pc-windows-msvc')
    if not root.exists():
        print('Downloading pinned source (~164 MiB)...')
        with tempfile.TemporaryDirectory(dir=base) as d:
            archive=Path(d)/'source.zip'
            urllib.request.urlretrieve(URL, archive)
            tree=extract(archive, Path(d))
            (tree/'.local-ready').write_text(REV)
            tree.rename(root)
    if not (root/'.local-ready').is_file() or (root/'.local-ready').read_text()!=REV:
        raise RuntimeError('Unknown folder. Extract this kit to a fresh folder.')
    rust=root/'rust-teste'
    env['CARGO_TARGET_DIR']=str(rust/'target-unica')
    env['CARGO_PROFILE_RELEASE_LTO']='thin'
    call('powershell.exe','-NoProfile','-ExecutionPolicy',policy,'-File',str(rust/'build-rust.ps1'),'-Unica','-SemSafari',cwd=root)
    dist=rust/'dist'/'WacOS-Unica'
    for f in ['WacOSSetup.exe','bin/WacOSShell.exe','bin/WacOSWindow.dll','bin/WacOSWindow32.dll']:
        if not (dist/f).is_file() or not (dist/f).stat().st_size:
            raise RuntimeError('Missing output: '+f)
    print('Build complete. Keep all files together. Installer NOT launched.',dist)
    os.startfile(str(dist))

if __name__=='__main__':
    try:
        run()
    except Exception as error:
        print('Stopped:',error)
        sys.exit(1)
