import { Injectable } from '@nestjs/common';
import { DatabaseEventDto } from '../../common/dtos/database.event.dto';
import { CommonJob } from '../../common/libraries/common.job';
import { QueueService } from '../../common/services/queue.service';
import { ItemCategoryEntity } from '../entities/item.category.entity';

@Injectable()
export class ItemCategoryJob extends CommonJob {
    constructor(protected readonly queueService: QueueService) {
        super('');
    }

    async handle(evt: DatabaseEventDto<ItemCategoryEntity>) {
        return evt.entity;
    }
}
