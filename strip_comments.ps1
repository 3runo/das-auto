$content = Get-Content app/src/state.rs
$newContent = $content | ForEach-Object {
    if ($_ -match '^//! ') {
        $_ -replace '^//! ', ''
    } else {
        $_
    }
}
$newContent | Set-Content app/src/state.rs
