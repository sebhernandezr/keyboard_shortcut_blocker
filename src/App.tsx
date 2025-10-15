import {invoke} from "@tauri-apps/api/core";
import {useEffect, useState} from "react";

function App() {
    let [loading, setLoading] = useState(true);
    let [list, setList] = useState<string[]>([]);
    useEffect(() => {
        void get();

        async function get() {
            const list = await invoke<string[]>("get_enabled_cmd");
            setList(list);
            setLoading(false);
        }
    }, [])

    async function setEnabled(enabled: boolean) {
        setLoading(true);
        const list = await invoke<string[]>("set_enabled_cmd", {enabled});
        setList(list);
        setLoading(false);
    }

    return (
        <>
            <button disabled={loading} onClick={async () => await setEnabled(true)}>enable</button>
            <button disabled={loading} onClick={async () => await setEnabled(false)}>disable</button>
            {loading
                ? <p>loading...</p>
                : <>
                    <p>#enabled: {list.length}</p>
                    <p style={{overflowWrap: "break-word"}}>list: {list.join(",")}</p>
                </>
            }
        </>
    );
}

export default App;
