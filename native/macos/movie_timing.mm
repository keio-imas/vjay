#import "movie.hpp"
#pragma clang diagnostic ignored "-Wdeprecated-declarations"

bool MovieTiming::open(AVAssetTrack *track, std::string &error) {
    for (AVAssetTrackSegment *segment in track.segments) {
        CMTimeMapping mapping = segment.timeMapping;
        if (!segment.isEmpty && CMTIMERANGE_IS_VALID(mapping.source)
            && CMTIMERANGE_IS_VALID(mapping.target)
            && CMTimeCompare(mapping.source.duration, kCMTimeZero) > 0
            && CMTimeCompare(mapping.target.duration, kCMTimeZero) > 0)
            edits.push_back(mapping);
    }
    AVSampleCursor *begin = [track makeSampleCursorAtFirstSampleInDecodeOrder];
    AVSampleCursor *end = [track makeSampleCursorAtLastSampleInDecodeOrder];
    if (!begin || !end) { error = "Video track has no samples"; return false; }
    [begin stepInPresentationOrderByCount:INT64_MIN];
    [end stepInPresentationOrderByCount:INT64_MAX];
    first = begin.presentationTimeStamp;
    last = end.presentationTimeStamp;
    if (!edits.empty()) {
        CMTime limit = CMTimeRangeGetEnd(edits.back().source);
        limit = CMTimeSubtract(limit, CMTimeMake(1, limit.timescale));
        if (CMTimeCompare(limit, last) < 0)
            last = [track makeSampleCursorWithPresentationTimeStamp:limit].presentationTimeStamp;
    }
    if (!CMTIME_IS_NUMERIC(first) || !CMTIME_IS_NUMERIC(last)) {
        error = "Video track has invalid sample timestamps"; return false;
    }
    return true;
}

CMTime MovieTiming::convert(CMTime time, bool inverse) const {
    if (edits.empty()) return time;
    CMTime result = time;
    for (const auto &mapping : edits) {
        CMTimeRange from = inverse ? mapping.source : mapping.target;
        CMTimeRange to = inverse ? mapping.target : mapping.source;
        if (CMTimeCompare(time, from.start) < 0) return to.start;
        result = CMTimeRangeGetEnd(to);
        if (CMTimeRangeContainsTime(from, time))
            return CMTimeMapTimeFromRangeToRange(time, from, to);
    }
    return result;
}
CMTime MovieTiming::source(CMTime time) const {
    CMTime result = convert(time, false);
    if (CMTimeCompare(result, first) < 0) return first;
    if (CMTimeCompare(result, last) > 0) return last;
    return result;
}
CMTime MovieTiming::presentation(CMTime time) const { return convert(time, true); }
