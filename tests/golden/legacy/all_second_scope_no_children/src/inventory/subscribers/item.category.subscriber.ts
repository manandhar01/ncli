import { DataSource, EventSubscriber } from 'typeorm';
import { CommonSubscriber } from '../../common/libraries/common.subscriber';
import { Auth } from '../../common/services/auth';
import { ItemCategoryEntity } from '../entities/item.category.entity';
import { ItemCategoryJob } from '../jobs/item.category.job';

@EventSubscriber()
export class ItemCategorySubscriber extends CommonSubscriber<ItemCategoryEntity> {
    constructor(
        protected readonly auth: Auth,
        protected readonly dataSource: DataSource,
        protected readonly entityJob: ItemCategoryJob,
    ) {
        super(auth);
        dataSource.subscribers.push(this);
    }

    listenTo() {
        return ItemCategoryEntity;
    }
}
