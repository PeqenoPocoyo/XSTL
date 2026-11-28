path = r'D:\XSTL\crates\xstl\src\ui\profiles.rs'
with open(path, 'r') as f:
    content = f.read()

# Fix register_save
old1 = """        if let Some(profile) = self.active_profile.as_ref().and_then(|id| self.profiles.get_mut(id)) {
            profile.saves.insert(game_id.to_string(), save_data);
            // Salvar perfil atualizado
            self.save_profile(profile)?;
            Ok(())
        } else {
            Err("Nenhum perfil ativo".to_string())
        }"""
new1 = """        let profile_id = self.active_profile.clone();
        if let Some(pid) = profile_id {
            if let Some(profile) = self.profiles.get_mut(&pid) {
                profile.saves.insert(game_id.to_string(), save_data);
                let profile_clone = profile.clone();
                self.save_profile(&profile_clone)?;
                return Ok(());
            }
        }
        Err("Nenhum perfil ativo".to_string())"""
assert old1 in content, "old1 not found"
content = content.replace(old1, new1)

# Fix record_play_time
old2 = """        if let Some(profile) = self.active_profile.as_ref().and_then(|id| self.profiles.get_mut(id)) {
            let entry = profile.play_history.entry(game_id.to_string()).or_insert(0);
            *entry += seconds;
            self.save_profile(profile)?;
            Ok(())
        } else {
            Err("Nenhum perfil ativo".to_string())
        }"""
new2 = """        let profile_id = self.active_profile.clone();
        if let Some(pid) = profile_id {
            if let Some(profile) = self.profiles.get_mut(&pid) {
                let entry = profile.play_history.entry(game_id.to_string()).or_insert(0);
                *entry += seconds;
                let profile_clone = profile.clone();
                self.save_profile(&profile_clone)?;
                return Ok(());
            }
        }
        Err("Nenhum perfil ativo".to_string())"""
assert old2 in content, "old2 not found"
content = content.replace(old2, new2)

with open(path, 'w') as f:
    f.write(content)
print('Done')