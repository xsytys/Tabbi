from collections import Counter
import hashlib, os, struct, zipfile, json
from pathlib import Path

def read_bundle(data):
    marker = bytes.fromhex("8b1202b96a612038727b930214d7a03213f5b9e6efae3318ee3b2dce24b36aae")
    i = struct.unpack_from("<Q",data,data.index(marker)-8)[0]
    version,minor,count=struct.unpack_from("<III",data,i)
    assert (version,minor)==(6,0)
    i+=13+data[i+12]+40
    for _ in range(count):
        off,size,compressed,kind=struct.unpack_from("<QQQB",data,i)
        i+=25
        n=shift=0
        while True:
            b=data[i]
            i+=1
            n|=(b&127)<<shift
            if b<128:break
            shift+=7
        name=data[i:i+n].decode("utf-8")
        i+=n
        length=compressed or size
        yield name,length,hashlib.sha256(data[off:off+length]).hexdigest()

def runtime_names(family):
    base=Path(os.environ.get("NUGET_PACKAGES",Path.home()/".nuget"/"packages"))/family/"10.0.16"/"runtimes"/"win-x64"
    return {f.name.lower() for f in base.rglob("*") if f.is_file()}

def analyze(archive):
    core=runtime_names("microsoft.netcore.app.runtime.win-x64")
    desktop=runtime_names("microsoft.windowsdesktop.app.runtime.win-x64")
    desktop.discard("system.security.cryptography.pkcs.dll")
    desktop.discard("system.security.cryptography.protecteddata.dll")
    with zipfile.ZipFile(archive) as z:
        totals=Counter()
        hashes=Counter()
        result={"zip":archive.stat().st_size,"payload":sum(x.file_size for x in z.infolist()),"pdb":sum(x.file_size for x in z.infolist() if x.filename.endswith(".pdb"))}
        setup=archive.with_name(archive.name.split("-Portable")[0]+"-Setup-x64.exe")
        if setup.exists() and "Net10" not in archive.name:result["setup"]=setup.stat().st_size
        for item in z.infolist():
            name=item.filename
            totals["licenses/" if name.startswith("licenses/") else name]+=item.file_size
        result["files"]=dict(totals)
        if "Tabbi.Service.exe" not in totals:return result
        data=z.read("Tabbi.Service.exe")
        result["host-in-zip"]=z.getinfo("Tabbi.Service.exe").compress_size
        parts=Counter()
        files={}
        for name,size,sha in read_bundle(data):
            base=name.split("/")[-1].lower()
            family=("OTD" if base.startswith("opentabletdriver") else "Host" if base.startswith("tabbi.") else
                    "Runtime" if base in core else "Desktop" if base in desktop else "Dependencies")
            parts[family]+=size
            hashes[sha]+=1
            files[name]=size
        parts["Apphost and layout"]=len(data)-sum(parts.values())
        result["sections"]=dict(parts)
        result["duplicates"]=sum(n-1 for n in hashes.values())
        result["members"]=len(files)
        result["biggest"]=sorted(files.items(),key=lambda x:-x[1])[:6]
        return result

if __name__=="__main__":
    for f in sorted(Path("dist").glob("Tabbi-*-Portable*-x64.zip")):
        print(f.name,json.dumps(analyze(f),ensure_ascii=False))
