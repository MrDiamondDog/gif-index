import { execSync } from "child_process";
import crypto from "crypto";
import fs from "fs";
import path from "path";

const outputFolder = "data/gifs";
const outputIndex = "discord-index.json"
const inputFile = "discord-gifs.json";

let successCount = 0;
let errorCount = 0;
let deletedCount = 0;

function hash(str) {
	return crypto
        .createHash("sha256")
        .update(str)
        .digest("hex");
}

function convert_gif(id, video_url) {
	try { fs.rmSync(path.join(outputFolder, `${id}.gif`)) } catch (e) { };
	fs.writeFileSync(path.join(outputFolder, `${id}.gif`), "");
	let stderr = "";
	try {
		execSync(`ffmpeg -v error -i '${video_url}' -vf "fps=0,scale=320:-1:flags=lanczos" -c:v pam -f image2pipe - | magick -delay 10 - -loop 0 -layers Optimize GIF:-`, { stdio: [0, fs.openSync(path.join(outputFolder, `${id}.gif`), "w"), stderr] });
	} catch (e) {
		console.error(`- ${video_url} failed to convert, skipping`);
		errorCount++;
		return stderr.includes("404") ? "404" : null;
	}
	return true;
}

async function import_gif(id, discord_gif) {
	console.log(`- hash: ${id}`);

	if (fs.existsSync(path.join(outputFolder, `${id}.gif`))) {
		if (fs.statSync(path.join(outputFolder, `${id}.gif`)).size <= 36) {
			console.log(`- already exists, but is likely an invalid file; rewriting.`);
			fs.rmSync(path.join(outputFolder, `${id}.gif`));
		} else {
			console.error(`- already exists, skipping`);
			return { id, tags: [] };
		}
	}

	const requiresConversion = !discord_gif.src.endsWith(".gif") && !discord_gif.src.includes("format=webp");
	console.log(`- requires conversion: ${requiresConversion}`);

	let error = "";
	if (!requiresConversion) {
		discord_gif.src = discord_gif.src.replace("format=webp", "format=gif");
		const res = await fetch(discord_gif.src)
			.then(res => {
				if (!res.ok) {
					if (discord_gif.src !== discord_gif.proxy) {
						console.log("- original src doesn't exist, trying with proxy");
						return "404 retry";
					}
					return "404";
				}
				return res;
			})
			.catch(e => error = e);
		if (res === "404 retry")
			return import_gif(id, { src: discord_gif.proxy, proxy: discord_gif.proxy });
		else if (res === "404")
			return "delete";
		else
			fs.writeFileSync(path.join(outputFolder, `${id}.gif`), await res.bytes());
	} else {
		const convert_res = convert_gif(id, discord_gif.proxy);
		if (convert_res === "404")
			return "delete";
		else if (!convert_res)
			return null;
		else
			console.log("- convert success");
	}

	if (error) {
		console.log(`- error: ${error}`);
		fs.rmSync(path.join(outputFolder, `${id}.gif`));
		errorCount++;
		return null;
	}

	// Some files just contain "This media no longer exists" or some shit so just delete those
	if (fs.statSync(path.join(outputFolder, `${id}.gif`)).size <= 100) {
		console.log(`- finished, but is likely broken. deleting`);
		fs.rmSync(path.join(outputFolder, `${id}.gif`));
		return "delete";
	}

	return { id, tags: [] };
}

const index = [];
let i = 0;
let discordGifs = JSON.parse(fs.readFileSync(inputFile, { encoding: "utf-8" }));
for (const gif of discordGifs) {
	console.log(`Importing ${gif.src} (${i}/${discordGifs.length})`);
	const id = hash(gif.src);
	const imported = await import_gif(id, gif);
	if (!imported)
		continue;
	if (imported === "delete") {
		discordGifs = discordGifs.filter(g => g.src !== gif.src);
		deletedCount++;
		continue;
	}
	i++;
	successCount++;
	index.push(imported);
}

fs.writeFileSync(inputFile, JSON.stringify(discordGifs, null, 4));
fs.writeFileSync(outputIndex, JSON.stringify(index, null, 4));

console.log("success: " + successCount)
console.log("deleted: " + deletedCount)
console.log("errors: " + errorCount)
